pub use self::reconcile::SyncReport;
use crate::package;
use bon::Builder;
use miette::Diagnostic;
use nonempty::NonEmpty;
use thiserror::Error;

mod frozen;
pub(crate) mod reconcile;

use crate::{
    build,
    config::Config,
    drivers::{InstallPackages, InstallPackagesError},
    operations::install,
    operations::{self, gen_luarc, gen_luaurc, install_project},
    package::db::PackageDB,
    pipeline::resolve,
    rockspec::{self, platform, Rockspec},
    tree::{self, EntryType, InstallTree},
    workspace::{self, TreeError, Workspace},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SyncMode {
    /// The lockfile may be rewritten. Missing dependencies are resolved from
    /// manifests, preferring locked versions.
    Open,
    /// The lockfile is authoritative. Nothing is resolved from manifests.
    Frozen,
}

#[derive(Clone, Debug)]
pub struct TargetSet {
    pub test: bool,
    pub members: NonEmpty<package::Name>,
}

impl TargetSet {
    pub fn all(workspace: &Workspace, test: bool) -> Self {
        Self {
            test,
            members: workspace
                .members()
                .clone()
                .map(|project| project.toml().package.clone()),
        }
    }

    pub fn member(member: package::Name, test: bool) -> Self {
        Self {
            test,
            members: NonEmpty::new(member),
        }
    }
}

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    InstallPackages(#[from] Box<InstallPackagesError>),
    #[error(transparent)]
    #[diagnostic(transparent)]
    InstallProject(Box<install_project::Error>),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Workspace(#[from] workspace::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    WorkspaceTree(#[from] TreeError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Tree(#[from] tree::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Project(#[from] rockspec::toml::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    PackageDB(#[from] package::db::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    GenLuaRc(#[from] gen_luarc::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    GenLuauRc(#[from] gen_luaurc::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Frozen(Box<frozen::Error>),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Resolve(#[from] resolve::Error),
}

impl From<InstallPackagesError> for Error {
    fn from(source: InstallPackagesError) -> Self {
        Self::InstallPackages(Box::new(source))
    }
}

impl From<install_project::Error> for Error {
    fn from(source: install_project::Error) -> Self {
        Self::InstallProject(Box::new(source))
    }
}

impl From<frozen::Error> for Error {
    fn from(source: frozen::Error) -> Self {
        Self::Frozen(Box::new(source))
    }
}

/// Reconciles a workspace's install trees with its dependencies.
#[derive(Builder)]
#[builder(start_fn = new, finish_fn(name = _build, vis = ""))]
pub struct Sync<'a> {
    #[builder(start_fn)]
    workspace: &'a Workspace,
    #[builder(start_fn)]
    config: &'a Config,

    mode: SyncMode,

    targets: TargetSet,

    #[builder(default = build::Behaviour::Force)]
    behaviour: build::Behaviour,

    /// Build only the dependencies, not the workspace members.
    #[builder(default = false)]
    only_deps: bool,

    /// Ignore the project's lockfile and don't create one.
    #[builder(default = false)]
    no_lock: bool,

    /// Whether to validate the integrity of installed packages (`Frozen` mode).
    validate_integrity: Option<bool>,
}

impl<State> SyncBuilder<'_, State>
where
    State: sync_builder::State + sync_builder::IsComplete,
{
    pub async fn sync(self) -> Result<SyncReport, Error> {
        let args = self._build();
        match args.mode {
            SyncMode::Open => sync_open(&args).await,
            SyncMode::Frozen => sync_frozen(&args).await,
        }
    }
}

async fn sync_open(args: &Sync<'_>) -> Result<SyncReport, Error> {
    let config = args.config;
    let workspace = args.workspace;

    let tree = workspace.tree(config)?;
    let build_tree = tree.build_tree(config)?;

    let active_platform = platform::Identifier::default();
    let regular = gather_dependencies(
        workspace,
        DependencyKind::Regular,
        &workspace.member_names()?,
        &active_platform,
    )?
    .into_iter()
    .filter(|spec| !tree.match_rocks(&spec.package).is_ok_and(|m| m.is_found()))
    .map(|spec| install::Spec {
        build_behaviour: build::Behaviour::Force,
        ..spec
    })
    .collect::<Vec<_>>();

    let build = gather_dependencies(
        workspace,
        DependencyKind::Build,
        &workspace.member_names()?,
        &active_platform,
    )?
    .into_iter()
    .filter(|spec| {
        !build_tree
            .match_rocks(&spec.package)
            .is_ok_and(|m| m.is_found())
    })
    .map(|spec| install::Spec {
        build_behaviour: build::Behaviour::Force,
        ..spec
    })
    .collect::<Vec<_>>();

    let test_tree = tree.test_tree(config)?;
    let test = if args.targets.test {
        gather_dependencies(
            workspace,
            DependencyKind::Test,
            &args.targets.members,
            &active_platform,
        )?
        .into_iter()
        .filter(|spec| {
            !test_tree
                .match_rocks(&spec.package)
                .is_ok_and(|m| m.is_found())
        })
        .map(|spec| install::Spec {
            build_behaviour: build::Behaviour::Force,
            ..spec
        })
        .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    let package_db = PackageDB::open(config, workspace).await?;

    let mut install = InstallPackages::new(config, &tree)
        .packages(regular)
        .build_packages(build)
        .package_db(package_db.clone());
    if !test.is_empty() {
        install = install.test_packages(test);
    }

    let (mut added, lockfile) = install.install().await?;

    if !args.no_lock {
        let mut workspace_lockfile = workspace.lockfile()?.write_guard();
        workspace_lockfile
            .write_platform_locks(
                config,
                workspace,
                package_db,
                &lockfile,
                &test_tree,
                &args.targets,
            )
            .await?;
    }

    if !args.only_deps {
        let projects = args
            .targets
            .members
            .iter()
            .map(|name| workspace.select_member(name))
            .collect::<Result<Vec<_>, _>>()?;
        for project in projects {
            added.push(
                operations::InstallProject::new()
                    .project(project)
                    .config(config)
                    .tree(&tree)
                    .behaviour(args.behaviour)
                    .workspace(workspace)
                    .build()
                    .await?,
            );
        }
    }

    if !args.no_lock {
        operations::GenLuaRc::new()
            .config(config)
            .workspace(workspace)
            .generate_luarc()
            .await?;
        operations::GenLuauRc::new()
            .config(config)
            .workspace(workspace)
            .generate_luau_rc()
            .await?;
    }

    Ok(SyncReport {
        added,
        removed: Vec::new(),
    })
}

#[derive(Clone, Copy)]
pub(crate) enum DependencyKind {
    Regular,
    Build,
    Test,
}

pub(crate) fn implicit_dependencies<R: Rockspec>(
    rockspec: &R,
    project: &crate::project::Project,
    kind: DependencyKind,
    platform: &platform::Identifier,
) -> Vec<package::Req> {
    match kind {
        DependencyKind::Regular => Vec::new(),
        DependencyKind::Build => rockspec.implicit_build_dependencies(platform),
        DependencyKind::Test => rockspec
            .test()
            .get(platform)
            .implicit_test_dependencies(project, rockspec.test_dependencies().get(platform)),
    }
}

pub(crate) fn gather_dependencies(
    workspace: &Workspace,
    kind: DependencyKind,
    members: &NonEmpty<package::Name>,
    platform: &platform::Identifier,
) -> Result<Vec<install::Spec>, Error> {
    let mut packages = Vec::new();
    for project in workspace.members() {
        if !members.contains(project.toml().package()) {
            continue;
        }
        let toml = project.toml().into_local()?;
        let manifest_dependencies = match kind {
            DependencyKind::Regular => toml.dependencies().get(platform),
            DependencyKind::Build => toml.build_dependencies().get(platform),
            DependencyKind::Test => toml.test_dependencies().get(platform),
        };
        let mut dependencies = manifest_dependencies
            .iter()
            .filter(|dependency| {
                !matches!(kind, DependencyKind::Test)
                    || !dependency.name().eq(&package::Name::new("lua".into()))
            })
            .map(|dependency| {
                install::Spec::new(dependency.package_req().clone(), EntryType::Entrypoint)
                    .build_behaviour(build::Behaviour::Ignore)
                    .pin(*dependency.pin())
                    .opt(*dependency.opt())
                    .maybe_source(dependency.source().clone())
                    .build()
            })
            .collect::<Vec<_>>();
        dependencies.extend(
            implicit_dependencies(&toml, project, kind, platform)
                .into_iter()
                .map(|dependency| {
                    install::Spec::new(dependency, EntryType::Entrypoint)
                        .build_behaviour(build::Behaviour::Ignore)
                        .build()
                }),
        );
        packages.extend(dependencies);
    }
    Ok(packages)
}

async fn sync_frozen(args: &Sync<'_>) -> Result<SyncReport, Error> {
    let report = frozen::Sync::new(args.workspace, args.config)
        .validate_integrity(args.validate_integrity.unwrap_or(true))
        .test(args.targets.test)
        .sync()
        .await?;
    Ok(report)
}

#[cfg(all(test, feature = "impure_tests"))]
mod tests {
    use crate::package;
    use std::path::PathBuf;

    use assert_fs::prelude::{FileWriteStr, PathChild, PathCopy};

    use crate::{
        config, lockfile::LockedPackageLockType, lua, package::db::PackageDB, tree::InstallTree,
        workspace::Workspace,
    };

    use super::{Sync, SyncMode, TargetSet};

    #[tokio::test]
    async fn installs_workspace_dependencies() {
        let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/sample-projects/dependencies/");
        let temp = assert_fs::TempDir::new().unwrap();
        temp.copy_from(sample, &["**"]).unwrap();

        let workspace = Workspace::from_exact(temp.path()).unwrap().unwrap();
        let config = config::Builder::new()
            .unwrap()
            .lua_version(Some(lua::Version::Lua51))
            .build()
            .unwrap();

        Sync::new(&workspace, &config)
            .mode(SyncMode::Open)
            .targets(TargetSet::all(&workspace, false))
            .only_deps(true)
            .sync()
            .await
            .unwrap();

        let lockfile = workspace.lockfile().unwrap();
        let rocks = lockfile.rocks(&LockedPackageLockType::Regular);
        assert!(rocks
            .values()
            .any(|pkg| pkg.name().to_string() == "lua-cjson"));
        assert!(rocks
            .values()
            .any(|pkg| pkg.name().to_string() == "plenary.nvim"));
    }

    #[tokio::test]
    async fn install_honors_locked_version() {
        let temp = assert_fs::TempDir::new().unwrap();
        let toml = temp.child("lux.toml");
        toml.write_str(
            r#"
            package = "locktest"
            version = "0.1.0"
            lua = ">=5.1"

            [build]
            type = "builtin"

            [dependencies]
            argparse = "==0.7.1-1"
            "#,
        )
        .unwrap();

        let config = config::Builder::new()
            .unwrap()
            .lua_version(Some(lua::Version::Lua51))
            .build()
            .unwrap();
        let name = package::Name::from("argparse");

        let workspace = Workspace::from_exact(temp.path()).unwrap().unwrap();
        Sync::new(&workspace, &config)
            .mode(SyncMode::Open)
            .targets(TargetSet::all(&workspace, false))
            .only_deps(true)
            .sync()
            .await
            .unwrap();
        let tree = workspace.tree(&config).unwrap();
        assert_eq!(
            tree.lockfile()
                .unwrap()
                .entrypoint(&name)
                .unwrap()
                .version()
                .to_string(),
            "0.7.1-1"
        );

        toml.write_str(
            r#"
            package = "locktest"
            version = "0.1.0"
            lua = ">=5.1"

            [build]
            type = "builtin"

            [dependencies]
            argparse = ">=0.7.1"
            "#,
        )
        .unwrap();
        std::fs::remove_dir_all(tree.root()).unwrap();

        let workspace = Workspace::from_exact(temp.path()).unwrap().unwrap();
        Sync::new(&workspace, &config)
            .mode(SyncMode::Open)
            .targets(TargetSet::all(&workspace, false))
            .only_deps(true)
            .sync()
            .await
            .unwrap();
        let tree = workspace.tree(&config).unwrap();
        assert_eq!(
            tree.lockfile()
                .unwrap()
                .entrypoint(&name)
                .unwrap()
                .version()
                .to_string(),
            "0.7.1-1"
        );
    }

    #[tokio::test]
    async fn install_without_lock_resolves_latest() {
        let temp = assert_fs::TempDir::new().unwrap();
        temp.child("lux.toml")
            .write_str(
                r#"
                package = "locktest"
                version = "0.1.0"
                lua = ">=5.1"

                [build]
                type = "builtin"

                [dependencies]
                argparse = ">=0.7.1"
                "#,
            )
            .unwrap();

        let config = config::Builder::new()
            .unwrap()
            .lua_version(Some(lua::Version::Lua51))
            .build()
            .unwrap();
        let name = package::Name::from("argparse");

        let workspace = Workspace::from_exact(temp.path()).unwrap().unwrap();
        Sync::new(&workspace, &config)
            .mode(SyncMode::Open)
            .targets(TargetSet::all(&workspace, false))
            .only_deps(true)
            .sync()
            .await
            .unwrap();
        let tree = workspace.tree(&config).unwrap();
        let installed = tree
            .lockfile()
            .unwrap()
            .entrypoint(&name)
            .unwrap()
            .version()
            .clone();
        let latest = PackageDB::from_config(&config)
            .await
            .unwrap()
            .latest_version(&name)
            .await
            .unwrap();
        assert_eq!(installed, latest);
        assert_ne!(installed.to_string(), "0.7.1-1");
    }

    #[tokio::test]
    async fn replaces_dependency_on_version_change() {
        let temp = assert_fs::TempDir::new().unwrap();
        let toml = temp.child("lux.toml");
        toml.write_str(
            r#"
            package = "versionchange"
            version = "0.1.0"
            lua = ">=5.1"

            [build]
            type = "builtin"

            [dependencies]
            argparse = "==0.7.1-1"
            "#,
        )
        .unwrap();

        let config = config::Builder::new()
            .unwrap()
            .lua_version(Some(lua::Version::Lua51))
            .build()
            .unwrap();
        let name = package::Name::from("argparse");

        let workspace = Workspace::from_exact(temp.path()).unwrap().unwrap();
        Sync::new(&workspace, &config)
            .mode(SyncMode::Open)
            .targets(TargetSet::all(&workspace, false))
            .only_deps(true)
            .sync()
            .await
            .unwrap();
        let tree = workspace.tree(&config).unwrap();
        assert_eq!(
            tree.lockfile()
                .unwrap()
                .entrypoint(&name)
                .unwrap()
                .version()
                .to_string(),
            "0.7.1-1"
        );

        toml.write_str(
            r#"
            package = "versionchange"
            version = "0.1.0"
            lua = ">=5.1"

            [build]
            type = "builtin"

            [dependencies]
            argparse = "==0.7.2-1"
            "#,
        )
        .unwrap();

        let workspace = Workspace::from_exact(temp.path()).unwrap().unwrap();
        Sync::new(&workspace, &config)
            .mode(SyncMode::Open)
            .targets(TargetSet::all(&workspace, false))
            .only_deps(true)
            .sync()
            .await
            .unwrap();
        let tree = workspace.tree(&config).unwrap();
        assert_eq!(
            tree.lockfile()
                .unwrap()
                .entrypoint(&name)
                .unwrap()
                .version()
                .to_string(),
            "0.7.2-1"
        );
    }
}
