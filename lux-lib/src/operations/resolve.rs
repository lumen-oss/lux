use std::collections::{HashMap, HashSet};

use bon::Builder;
use miette::Diagnostic;
use serde::Serialize;
use thiserror::Error;

use crate::{
    build,
    config::Config,
    lockfile::locked_package,
    operations::install,
    package,
    package::db::{self, PackageDB},
    pipeline::resolve::{self as pipeline_resolve, ResolvePackageDependencies, ResolvedPackage},
    rockspec,
    tree::EntryType,
};

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    PackageDB(#[from] db::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Resolve(#[from] pipeline_resolve::Error),
    #[error("no resolved package found for '{0}'")]
    PackageNotFound(package::Req),
}

/// A package and its transitive runtime dependencies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Dependency {
    pub name: package::Name,
    pub version: package::Version,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub dependencies: Vec<Dependency>,
}

/// A package's rockspec and runtime dependency tree.
pub struct ResolvedDependencies {
    pub rockspec: rockspec::lua::Remote,
    pub dependencies: Vec<Dependency>,
}

/// Resolves the transitive runtime dependency tree of a package.
#[derive(Builder)]
#[builder(start_fn = new, finish_fn(name = _dependencies, vis = ""))]
pub struct Dependencies<'a> {
    #[builder(start_fn)]
    package_req: &'a package::Req,
    #[builder(start_fn)]
    config: &'a Config,
    package_db: Option<PackageDB>,
}

impl<State> DependenciesBuilder<'_, State>
where
    State: dependencies_builder::IsComplete,
{
    pub async fn resolve(self) -> Result<ResolvedDependencies, Error> {
        let args = self._dependencies();

        let package_db = match args.package_db {
            Some(package_db) => package_db,
            None => PackageDB::from_config(args.config).await?,
        };

        let resolved = ResolvePackageDependencies::new(package_db, args.config)
            .packages(vec![install::Spec::new(
                args.package_req.clone(),
                EntryType::DependencyOnly,
            )
            .build_behaviour(build::Behaviour::Ignore)
            .build()])
            .resolve()
            .await?;

        let mut packages = resolved.regular.unwrap_or_default();
        let root_id = root_id(&packages, args.package_req)?;
        let root = packages
            .remove(&root_id)
            .ok_or_else(|| Error::PackageNotFound(args.package_req.clone()))?;

        let mut visited = HashSet::new();
        let mut dependencies: Vec<Dependency> = root
            .spec
            .dependencies()
            .into_iter()
            .filter_map(|id| packages.get(id))
            .map(|package| dependency_tree_node(package, &packages, &mut visited))
            .collect();
        dependencies.sort_by(|a, b| a.name.cmp(&b.name));

        Ok(ResolvedDependencies {
            rockspec: root.rockspec,
            dependencies,
        })
    }
}

fn root_id(
    packages: &HashMap<locked_package::ID, ResolvedPackage>,
    package_req: &package::Req,
) -> Result<locked_package::ID, Error> {
    let referenced: HashSet<&locked_package::ID> = packages
        .values()
        .flat_map(|package| package.spec.dependencies())
        .collect();
    packages
        .values()
        .find(|package| {
            package.spec.name() == package_req.name() && !referenced.contains(&package.spec.id())
        })
        .map(|package| package.spec.id())
        .ok_or_else(|| Error::PackageNotFound(package_req.clone()))
}

fn dependency_tree_node(
    package: &ResolvedPackage,
    packages: &HashMap<locked_package::ID, ResolvedPackage>,
    visited: &mut HashSet<locked_package::ID>,
) -> Dependency {
    let mut dependencies = Vec::new();
    if visited.insert(package.spec.id()) {
        dependencies.extend(
            package
                .spec
                .dependencies()
                .into_iter()
                .filter_map(|id| packages.get(id))
                .map(|package| dependency_tree_node(package, packages, visited)),
        );
        dependencies.sort_by(|a, b| a.name.cmp(&b.name));
    }
    Dependency {
        name: package.spec.name().clone(),
        version: package.spec.version().clone(),
        dependencies,
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use proptest::prelude::*;

    use super::*;
    use crate::{config, pipeline::discover::FoundPackage, remote, rockspec::Rockspec};

    fn rockspec(package: &str, dependencies: &[&str]) -> String {
        let dependencies = if dependencies.is_empty() {
            String::new()
        } else {
            let list = dependencies
                .iter()
                .map(|dependency| format!("'{dependency}'"))
                .collect::<Vec<_>>()
                .join(", ");
            format!("\ndependencies = {{ {list} }}")
        };
        format!(
            "rockspec_format = '1.0'\npackage = '{package}'\nversion = '1.0.0-1'\n\
             source = {{ url = 'https://example.com/{package}.zip' }}{dependencies}"
        )
    }

    fn local_packages(rockspecs: &[String]) -> PackageDB {
        PackageDB::from_local(
            rockspecs
                .iter()
                .map(|content| {
                    let rockspec = rockspec::lua::Remote::new(content)
                        .unwrap_or_else(|err| unreachable!("invalid test rockspec: {err}"));
                    FoundPackage {
                        remote: remote::Package::new(
                            package::Spec::new(
                                rockspec.package().clone(),
                                rockspec.version().clone(),
                            ),
                            remote::package::Source::RockspecContent(content.clone()),
                            None,
                        ),
                        rockspec,
                        artifact: None,
                    }
                })
                .collect(),
        )
    }

    fn config() -> Config {
        config::Builder::default()
            .lua_version(Some(crate::lua::Version::Lua51))
            .build()
            .expect("valid test config")
    }

    fn dependency_edges() -> impl Strategy<Value = Vec<Vec<usize>>> {
        (1usize..6).prop_flat_map(|node_count| {
            prop::collection::vec(any::<bool>(), node_count * node_count).prop_map(move |flags| {
                (0..node_count)
                    .map(|from| {
                        (from + 1..node_count)
                            .filter(|to| flags[from * node_count + to])
                            .collect()
                    })
                    .collect()
            })
        })
    }

    fn rockspecs(edges: &[Vec<usize>]) -> Vec<String> {
        let names: Vec<String> = (0..edges.len()).map(|index| format!("p{index}")).collect();
        edges
            .iter()
            .enumerate()
            .map(|(from, tos)| {
                let dependencies: Vec<&str> = tos.iter().map(|to| names[*to].as_str()).collect();
                rockspec(&names[from], &dependencies)
            })
            .collect()
    }

    fn reachable(edges: &[Vec<usize>], root: usize) -> HashSet<usize> {
        let mut reachable = HashSet::new();
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            if reachable.insert(node) {
                pending.extend(edges[node].iter().copied());
            }
        }
        reachable
    }

    type Edges = HashSet<(String, String)>;

    fn collect_edges(dependency: &Dependency, parent: &str, edges: &mut Edges) {
        edges.insert((parent.to_string(), dependency.name.to_string()));
        for child in &dependency.dependencies {
            collect_edges(child, &dependency.name.to_string(), edges);
        }
    }

    fn assert_sorted(dependencies: &[Dependency]) {
        assert!(dependencies
            .windows(2)
            .all(|window| window[0].name <= window[1].name));
        for dependency in dependencies {
            assert_sorted(&dependency.dependencies);
        }
    }

    proptest! {
        #[test]
        fn tree_matches_the_declared_dependency_graph(edges in dependency_edges()) {
            let runtime = tokio::runtime::Builder::new_current_thread()
                .build()
                .expect("valid test runtime");

            let resolved = runtime
                .block_on(
                    Dependencies::new(&"p0".parse().unwrap(), &config())
                        .package_db(local_packages(&rockspecs(&edges)))
                        .resolve(),
                )
                .expect("resolution succeeds");

            let mut actual = Edges::new();
            for dependency in &resolved.dependencies {
                collect_edges(dependency, "p0", &mut actual);
            }

            let expected: Edges = reachable(&edges, 0)
                .into_iter()
                .flat_map(|from| {
                    let name = format!("p{from}");
                    edges[from]
                        .iter()
                        .map(move |to| (name.clone(), format!("p{to}")))
                })
                .collect();

            prop_assert_eq!(actual, expected);
            assert_sorted(&resolved.dependencies);
        }
    }
}
