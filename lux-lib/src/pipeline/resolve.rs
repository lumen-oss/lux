use crate::lockfile::locked_package;
use crate::package;
use crate::remote;
use crate::rockspec;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use bon::Builder;
use itertools::Itertools;
use miette::Diagnostic;
use thiserror::Error;
use tokio::task::JoinSet;

use crate::{
    build,
    config::Config,
    lockfile::{
        LockedPackage, LockedPackageLockType, OptState, PackageLock, PinnedState,
        RemotePackageSourceUrl,
    },
    operations::install,
    package::db::PackageDB,
    rockspec::{platform, Rockspec},
    tree::EntryType,
};

use super::{
    discover::{self, Discover, FoundPackage},
    materialise::{Error as MaterialiseError, Materialise, MaterialisedPackage, PackageSource},
    Artifacts,
};

/// The build dependencies of a rockspec that still need to be installed, with the
/// LuaRocks build backend (if any) first.
pub(crate) fn build_dependencies_to_install<R: Rockspec>(
    rockspec: &R,
    platform: &platform::Identifier,
) -> Vec<package::Name> {
    let mut names = rockspec
        .build_dependencies()
        .get(platform)
        .iter()
        .filter(|dep| {
            !matches!(
                dep.name().to_string().as_str(),
                "luarocks-build-rust-mlua"
                    | "luarocks-build-rust-binary"
                    | "luarocks-build-treesitter-parser"
            )
        })
        .map(|dep| dep.name().clone())
        .collect_vec();

    if let Some(backend) = rockspec.luarocks_build_backend_name(platform) {
        names.insert(0, backend);
    }
    names
}

pub(crate) struct ResolvedPackage {
    pub(crate) spec: locked_package::Spec,
    pub(crate) rockspec: rockspec::lua::Remote,
    pub(crate) source: remote::package::Source,
    pub(crate) source_url: Option<RemotePackageSourceUrl>,
    pub(crate) entry_type: EntryType,
    pub(crate) build_behaviour: build::Behaviour,
    pub(crate) artifact: Option<PackageSource>,
}

pub(crate) type ResolvedArtifacts = Artifacts<HashMap<locked_package::ID, ResolvedPackage>>;

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Discover(#[from] Box<discover::Error>),
    #[error("cyclic dependency detected:\n{0}")]
    CyclicDependency(String),
    #[error(transparent)]
    Join(#[from] tokio::task::JoinError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Materialise(#[from] MaterialiseError),
}

impl From<discover::Error> for Error {
    fn from(err: discover::Error) -> Self {
        Self::Discover(Box::new(err))
    }
}

#[derive(Builder)]
#[builder(start_fn = new, finish_fn(name = _build, vis = ""))]
pub(crate) struct ResolvePackageDependencies<'a> {
    #[builder(start_fn)]
    pub(crate) package_db: PackageDB,
    #[builder(start_fn)]
    pub(crate) config: &'a Config,
    #[builder(field)]
    pub(crate) packages: Artifacts<Vec<install::Spec>>,
    #[builder(default)]
    pub(crate) installed: HashMap<LockedPackageLockType, Vec<LockedPackage>>,
    #[builder(default)]
    pub(crate) platform: platform::Identifier,
}

impl<State> ResolvePackageDependenciesBuilder<'_, State>
where
    State: resolve_package_dependencies_builder::State,
{
    fn set(mut self, section: LockedPackageLockType, packages: Vec<install::Spec>) -> Self {
        *self.packages.get_mut(section) = Some(packages);
        self
    }

    pub(crate) fn packages(self, packages: Vec<install::Spec>) -> Self {
        self.set(LockedPackageLockType::Regular, packages)
    }

    pub(crate) fn build_packages(self, packages: Vec<install::Spec>) -> Self {
        self.set(LockedPackageLockType::Build, packages)
    }

    pub(crate) fn test_packages(self, packages: Vec<install::Spec>) -> Self {
        self.set(LockedPackageLockType::Test, packages)
    }
}

impl<State> ResolvePackageDependenciesBuilder<'_, State>
where
    State: resolve_package_dependencies_builder::State
        + resolve_package_dependencies_builder::IsComplete,
{
    pub(crate) async fn resolve(self) -> Result<ResolvedArtifacts, Error> {
        let args = self._build();
        Resolver::new(args.package_db, args.config, args.platform, args.installed)
            .run(args.packages)
            .await
    }
}

pub(crate) async fn lock_sections(
    config: &Config,
    platform: &platform::Identifier,
    roots: Artifacts<Vec<install::Spec>>,
    package_db: PackageDB,
) -> Result<Artifacts<PackageLock>, Error> {
    let Artifacts {
        regular,
        build,
        test,
    } = roots;
    let mut resolve =
        ResolvePackageDependencies::new(package_db, config).platform(platform.clone());
    if let Some(roots) = regular {
        resolve = resolve.packages(roots);
    }
    if let Some(roots) = build {
        resolve = resolve.build_packages(roots);
    }
    if let Some(roots) = test {
        resolve = resolve.test_packages(roots);
    }
    let resolved = resolve.resolve().await?;
    let artifacts = Materialise::new(config)
        .platform(platform.clone())
        .resolved(resolved)
        .materialise()
        .await?;
    let Artifacts {
        regular,
        build,
        test,
    } = artifacts;
    let lock_from_artifacts = |packages: HashMap<locked_package::ID, MaterialisedPackage>| {
        PackageLock::from_packages(
            packages
                .into_values()
                .map(|package| (package.package, package.entry_type)),
        )
    };
    Ok(Artifacts {
        regular: regular.map(lock_from_artifacts),
        build: build.map(lock_from_artifacts),
        test: test.map(lock_from_artifacts),
    })
}

/// Identifies a single discovery request. Two requests with the same key resolve to the
/// same package, so the diamond problem is solved by only discovering each key once.
#[derive(Clone, PartialEq, Eq, Hash)]
struct RequestKey {
    section: LockedPackageLockType,
    package: package::Req,
    pin: PinnedState,
    opt: OptState,
}

impl RequestKey {
    fn from_install_spec(section: LockedPackageLockType, spec: &install::Spec) -> Self {
        Self {
            section,
            package: spec.package.clone(),
            pin: spec.pin,
            opt: spec.opt,
        }
    }
}

/// A discovered node in the dependency graph.
struct Node {
    install_spec: install::Spec,
    id: locked_package::ID,
    found: FoundPackage,
    children: Vec<(bool, RequestKey)>,
}

struct Resolver {
    package_db: PackageDB,
    config: Arc<Config>,
    platform: platform::Identifier,
    max_concurrent: usize,
    joinset: JoinSet<(RequestKey, install::Spec, Result<FoundPackage, Error>)>,
    pending: VecDeque<(RequestKey, install::Spec)>,
    seen: HashSet<RequestKey>,
    nodes: HashMap<RequestKey, Node>,
    resolved: ResolvedArtifacts,
    installed: HashMap<LockedPackageLockType, Vec<LockedPackage>>,
    installed_ids: HashMap<RequestKey, locked_package::ID>,
}

impl Resolver {
    fn new(
        package_db: PackageDB,
        config: &Config,
        platform: platform::Identifier,
        installed: HashMap<LockedPackageLockType, Vec<LockedPackage>>,
    ) -> Self {
        Self::with_max_concurrent(
            package_db,
            Arc::new(config.clone()),
            config.max_jobs(),
            platform,
            installed,
        )
    }

    fn with_max_concurrent(
        package_db: PackageDB,
        config: Arc<Config>,
        max_concurrent: usize,
        platform: platform::Identifier,
        installed: HashMap<LockedPackageLockType, Vec<LockedPackage>>,
    ) -> Self {
        Self {
            package_db,
            config,
            platform,
            max_concurrent,
            joinset: JoinSet::new(),
            pending: VecDeque::new(),
            seen: HashSet::new(),
            nodes: HashMap::new(),
            resolved: ResolvedArtifacts::default(),
            installed,
            installed_ids: HashMap::new(),
        }
    }

    async fn run(
        mut self,
        packages: Artifacts<Vec<install::Spec>>,
    ) -> Result<ResolvedArtifacts, Error> {
        for (section, specs) in packages {
            let Some(specs) = specs else {
                continue;
            };
            // Mark the section as requested even if it resolves to nothing.
            self.resolved
                .get_mut(section)
                .get_or_insert_with(HashMap::new);
            for spec in specs {
                let key = RequestKey::from_install_spec(section, &spec);
                self.enqueue(key, spec);
            }
        }

        self.spawn_ready();
        while let Some(joined) = self.joinset.join_next().await {
            let (key, spec, result) = joined.map_err(Error::Join)?;
            self.on_discovered(key, spec, result?);
            self.spawn_ready();
        }

        detect_cycles(&self.nodes)?;
        Ok(self.assemble())
    }

    /// Registers a request for discovery, unless it has already been seen.
    fn enqueue(&mut self, key: RequestKey, spec: install::Spec) {
        if self.seen.insert(key.clone()) {
            self.pending.push_back((key, spec));
        }
    }

    /// Spawns queued discoveries up to the configured concurrency limit.
    fn spawn_ready(&mut self) {
        while self.joinset.len() < self.max_concurrent {
            let Some((key, spec)) = self.pending.pop_front() else {
                break;
            };
            let package_db = self.package_db.clone();
            let config = Arc::clone(&self.config);
            let task_spec = spec.clone();
            self.joinset.spawn(async move {
                let result = Discover::new(package_db, &config)
                    .discover(&task_spec)
                    .await
                    .map_err(|err| err.into());
                (key, spec, result)
            });
        }
    }

    /// Records a discovered package and queues any children it introduces.
    fn on_discovered(&mut self, key: RequestKey, spec: install::Spec, found: FoundPackage) {
        let section = key.section;
        let is_binary = matches!(
            found.remote.source,
            remote::package::Source::LuarocksBinaryRock(_)
        );
        let constraint = spec
            .constraint
            .clone()
            .unwrap_or_else(|| spec.package.version_req().clone().into());
        let id = locked_package::ID::new(
            found.remote.spec.name(),
            found.remote.spec.version(),
            spec.pin,
            spec.opt,
            constraint,
        );

        let mut child_specs: Vec<(bool, RequestKey, install::Spec)> = Vec::new();
        if !is_binary {
            for child_spec in build_dependency_specs(&found.rockspec, &spec, &self.platform) {
                push_child(&mut child_specs, true, section, child_spec);
            }
        }
        for dependency in found.rockspec.dependencies().get(&self.platform) {
            let child_spec =
                install::Spec::new(dependency.package_req().clone(), EntryType::DependencyOnly)
                    .build_behaviour(build::Behaviour::Ignore)
                    .pin(spec.pin)
                    .opt(spec.opt)
                    .maybe_source(dependency.source().clone())
                    .build();
            push_child(&mut child_specs, false, section, child_spec);
        }

        let children = child_specs
            .iter()
            .map(|(is_build, child_key, _)| (*is_build, child_key.clone()))
            .collect();
        self.resolved
            .get_mut(section)
            .get_or_insert_with(HashMap::new);
        self.nodes.insert(
            key,
            Node {
                install_spec: spec,
                id,
                found,
                children,
            },
        );

        for (is_build, child_key, child_spec) in child_specs {
            let child_section = if is_build {
                LockedPackageLockType::Build
            } else {
                section
            };
            if let Some(installed_id) = self.installed_match(child_section, &child_spec) {
                self.installed_ids.insert(child_key, installed_id);
            } else {
                self.enqueue(child_key, child_spec);
            }
        }
    }

    fn installed_match(
        &self,
        section: LockedPackageLockType,
        spec: &install::Spec,
    ) -> Option<locked_package::ID> {
        if !matches!(spec.build_behaviour, build::Behaviour::Ignore) || spec.source.is_some() {
            return None;
        }
        self.installed
            .get(&section)?
            .iter()
            .rev()
            .find(|package| {
                package.name() == spec.package.name()
                    && spec.package.version_req().matches(package.version())
            })
            .map(|package| package.id())
    }

    /// Computes the final specs and assembles the resolved packages now that discovery is
    /// complete and every child id is known.
    fn assemble(self) -> ResolvedArtifacts {
        let Resolver {
            nodes,
            mut resolved,
            installed_ids,
            ..
        } = self;

        let mut ids: HashMap<RequestKey, locked_package::ID> = nodes
            .iter()
            .map(|(key, node)| (key.clone(), node.id.clone()))
            .collect();
        for (key, id) in installed_ids {
            ids.entry(key).or_insert(id);
        }

        for (key, node) in nodes {
            let Node {
                install_spec,
                id,
                found,
                children,
            } = node;
            let dependencies = children
                .iter()
                .filter(|(is_build, _)| !is_build)
                .map(|(_, child)| ids[child].clone())
                .collect_vec();
            let build_dependencies = children
                .iter()
                .filter(|(is_build, _)| *is_build)
                .map(|(_, child)| ids[child].clone())
                .collect_vec();
            let constraint = install_spec
                .constraint
                .clone()
                .unwrap_or_else(|| install_spec.package.version_req().clone().into());

            let spec = locked_package::Spec::new(
                found.remote.spec.name(),
                found.remote.spec.version(),
                constraint,
                dependencies,
                build_dependencies,
                &install_spec.pin,
                &install_spec.opt,
            );
            let package = ResolvedPackage {
                spec,
                rockspec: found.rockspec,
                source: found.remote.source,
                source_url: found.remote.source_url,
                entry_type: install_spec.entry_type,
                build_behaviour: install_spec.build_behaviour,
                artifact: found.artifact,
            };

            resolved
                .get_mut(key.section)
                .get_or_insert_with(HashMap::new)
                .entry(id)
                .or_insert(package);
        }

        resolved
    }
}

/// Adds a child request unless an equivalent request is already present.
fn push_child(
    children: &mut Vec<(bool, RequestKey, install::Spec)>,
    is_build: bool,
    section: LockedPackageLockType,
    spec: install::Spec,
) {
    let child_section = if is_build {
        LockedPackageLockType::Build
    } else {
        section
    };
    let child_key = RequestKey::from_install_spec(child_section, &spec);
    if !children
        .iter()
        .any(|(_, existing, _)| existing == &child_key)
    {
        children.push((is_build, child_key, spec));
    }
}

/// Graph colouring algorithm for cycle detection.
fn detect_cycles(nodes: &HashMap<RequestKey, Node>) -> Result<(), Error> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Colour {
        /// Not yet visited
        White,
        /// On path: revisiting it indicates a cycle
        Grey,
        /// Fully explored
        Black,
    }

    let mut colors: HashMap<&RequestKey, Colour> = HashMap::with_capacity(nodes.len());

    for start in nodes.keys() {
        if colors.get(start).copied().unwrap_or(Colour::White) != Colour::White {
            continue;
        }
        colors.insert(start, Colour::Grey);
        let mut stack: Vec<(&RequestKey, usize)> = vec![(start, 0)];
        let mut path: Vec<&RequestKey> = vec![start];

        while let Some(&(node, index)) = stack.last() {
            let children = &nodes[node].children;
            if index < children.len() {
                if let Some(top) = stack.last_mut() {
                    top.1 += 1;
                }
                let child = &children[index].1;
                if !nodes.contains_key(child) {
                    continue;
                }
                match colors.get(child).copied().unwrap_or(Colour::White) {
                    Colour::White => {
                        colors.insert(child, Colour::Grey);
                        path.push(child);
                        stack.push((child, 0));
                    }
                    Colour::Grey => {
                        let Some(position) = path.iter().position(|key| *key == child) else {
                            continue;
                        };
                        let chain = path[position..]
                            .iter()
                            .map(|key| key.package.name().to_string())
                            .chain(std::iter::once(child.package.name().to_string()))
                            .collect_vec()
                            .join(" -> ");
                        return Err(Error::CyclicDependency(chain));
                    }
                    Colour::Black => {}
                }
            } else {
                colors.insert(node, Colour::Black);
                stack.pop();
                path.pop();
            }
        }
    }

    Ok(())
}

fn build_dependency_specs(
    rockspec: &rockspec::lua::Remote,
    parent: &install::Spec,
    platform: &platform::Identifier,
) -> Vec<install::Spec> {
    build_dependencies_to_install(rockspec, platform)
        .into_iter()
        .filter_map(|name| {
            rockspec
                .build_dependencies()
                .get(platform)
                .iter()
                .find(|dep| dep.name() == &name)
                .map(|dep| {
                    install::Spec::new(dep.package_req().clone(), EntryType::Entrypoint)
                        .build_behaviour(build::Behaviour::Ignore)
                        .pin(parent.pin)
                        .opt(parent.opt)
                        .maybe_source(dep.source().clone())
                        .build()
                })
                .or_else(|| {
                    Some(
                        install::Spec::new(package::Req::from(name), EntryType::Entrypoint)
                            .build_behaviour(build::Behaviour::Ignore)
                            .pin(parent.pin)
                            .opt(parent.opt)
                            .build(),
                    )
                })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::config;
    use crate::lockfile::locked_package;
    use crate::lockfile::{self};
    use crate::remote;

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
            "rockspec_format = '1.0'\npackage = '{package}'\nversion = '1.0.0-1'\nsource = {{ url = 'https://example.com/{package}.zip' }}{dependencies}"
        )
    }

    fn local_packages(rockspecs: &[String]) -> PackageDB {
        PackageDB::from_local(
            rockspecs
                .iter()
                .map(|content| {
                    let rockspec = match rockspec::lua::Remote::new(content) {
                        Ok(rockspec) => rockspec,
                        Err(err) => unreachable!("invalid test rockspec: {err}"),
                    };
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

    fn install_spec(name: &str) -> install::Spec {
        let package = match name.parse::<package::Req>() {
            Ok(package) => package,
            Err(err) => unreachable!("invalid package req: {err}"),
        };
        install::Spec::new(package, EntryType::Entrypoint)
            .build_behaviour(build::Behaviour::Ignore)
            .build()
    }

    fn installed_package(name: &str) -> LockedPackage {
        let spec = package::Spec::parse(name.to_string(), "1.0.0-1".to_string()).unwrap();
        LockedPackage::from(
            &spec,
            lockfile::Constraint::Unconstrained,
            remote::package::Source::Test,
            None,
            locked_package::Hashes {
                rockspec: "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
                    .parse()
                    .unwrap(),
                source: "sha256-AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA"
                    .parse()
                    .unwrap(),
            },
        )
    }

    fn roots(spec: install::Spec) -> Artifacts<Vec<install::Spec>> {
        Artifacts {
            regular: Some(vec![spec]),
            build: None,
            test: None,
        }
    }

    fn test_config() -> Arc<Config> {
        let builder = match config::Builder::new() {
            Ok(builder) => builder,
            Err(err) => unreachable!("invalid test config: {err}"),
        };
        let config = match builder.build() {
            Ok(config) => config,
            Err(err) => unreachable!("invalid test config: {err}"),
        };
        Arc::new(config)
    }

    #[tokio::test]
    async fn diamond_problem() {
        let packages = local_packages(&[
            rockspec("a", &["b", "c"]),
            rockspec("b", &["d"]),
            rockspec("c", &["d"]),
            rockspec("d", &[]),
        ]);

        let resolved = match Resolver::with_max_concurrent(
            packages,
            test_config(),
            8,
            platform::Identifier::default(),
            HashMap::new(),
        )
        .run(roots(install_spec("a")))
        .await
        {
            Ok(resolved) => resolved,
            Err(err) => panic!("resolution failed: {err}"),
        };

        assert_eq!(resolved.regular.as_ref().map(|rocks| rocks.len()), Some(4));
    }

    #[tokio::test]
    async fn installed_dependency_is_reused() {
        let packages = local_packages(&[rockspec("a", &["d"])]);
        let installed =
            HashMap::from([(LockedPackageLockType::Regular, vec![installed_package("d")])]);

        let resolved = Resolver::with_max_concurrent(
            packages,
            test_config(),
            8,
            platform::Identifier::default(),
            installed,
        )
        .run(roots(install_spec("a")))
        .await
        .unwrap();

        assert_eq!(resolved.regular.as_ref().map(|rocks| rocks.len()), Some(1));
    }

    #[tokio::test]
    async fn cyclic_dependencies_are_rejected() {
        let packages = local_packages(&[rockspec("a", &["b"]), rockspec("b", &["a"])]);

        let result = Resolver::with_max_concurrent(
            packages,
            test_config(),
            8,
            platform::Identifier::default(),
            HashMap::new(),
        )
        .run(roots(install_spec("a")))
        .await;

        assert!(matches!(result, Err(Error::CyclicDependency(_))));
    }
}
