use lux_lib::package;
use std::{collections::HashSet, path::PathBuf, str::FromStr};

use itertools::Itertools;
use lux_lib::{
    config::Config,
    drivers::sync::{Sync, SyncMode, TargetSet},
    git, lua,
    tree::Tree,
    workspace::Workspace,
};
use miette::{Context, Result};
use walkdir::WalkDir;

pub fn top_level_ignored_files(project: &Workspace) -> Vec<PathBuf> {
    let top_level_project_files = ignore::WalkBuilder::new(project.root())
        .max_depth(Some(1))
        .build()
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let file = entry.into_path();
            if file.is_dir() || file.extension().is_some_and(|ext| ext == "lua") {
                Some(file)
            } else {
                None
            }
        })
        .collect::<HashSet<_>>();

    let top_level_files = WalkDir::new(project.root())
        .max_depth(1)
        .into_iter()
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let file = entry.into_path();
            if file.is_dir() || file.extension().is_some_and(|ext| ext == "lua") {
                Some(file)
            } else {
                None
            }
        })
        .collect::<HashSet<_>>();

    top_level_files
        .difference(&top_level_project_files)
        .cloned()
        .collect_vec()
}

/// Used for parsing alternatives between a git URL shorthand and a package requirement.
// The `FromStr` instance tries to parse a git URL shorthand first (expecting a git host prefix),
// and then a package requirement.
#[derive(Debug, Clone)]
pub enum PackageReqOrGitShorthand {
    PackageReq(package::Req),
    GitShorthand(git::remote::Shorthand),
}

impl FromStr for PackageReqOrGitShorthand {
    type Err = miette::Report;

    fn from_str(s: &str) -> std::result::Result<Self, Self::Err> {
        match git::remote::Shorthand::parse_with_prefix(s) {
            Ok(shorthand) => Ok(Self::GitShorthand(shorthand)),
            Err(_) => Ok(Self::PackageReq(package::Req::parse(s)?)),
        }
    }
}

/// Get the current workspaces tree, or fall back to
/// the user tree if not in a project
pub fn current_workspace_or_user_tree(config: &Config) -> Result<Tree> {
    let workspace = Workspace::current()?;
    Ok(match &workspace {
        Some(workspace) => workspace.tree(config)?,
        None => {
            let lua_version = lua::Version::from(config)?.clone();
            config.user_tree(lua_version)?
        }
    })
}

pub async fn sync_dependencies_if_locked(
    workspace: &Workspace,
    config: &Config,
    targets: TargetSet,
) -> Result<()> {
    // NOTE: We only update the lockfile if one exists.
    // Otherwise, the next `lx build` will remove the packages.
    Sync::new(workspace, config)
        .mode(SyncMode::Frozen)
        .targets(targets)
        .sync()
        .await
        .wrap_err("syncing dependencies with the workspace lockfile failed.")?;
    Ok(())
}

pub fn exists_matching_workspace_member(package_req: &package::Req) -> Result<bool> {
    let workspace = Workspace::current()?;
    Ok(workspace.is_some_and(|ws| {
        ws.select_member(package_req.name()).is_ok_and(|project| {
            project
                .toml()
                .version()
                .is_ok_and(|version| package_req.version_req().matches(&version))
        })
    }))
}

#[cfg(all(test, feature = "impure_tests"))]
mod tests {
    use assert_fs::{prelude::PathCopy, TempDir};
    use flaky_test::flaky_test;
    use lux_lib::{config, operations::Test, workspace::Workspace};
    use serial_test::serial;
    use std::path::PathBuf;

    use super::*;

    #[serial]
    #[flaky_test(tokio, times = 5)]
    async fn sync_dependencies_if_locked_keeps_test_dependencies_for_test_runner() {
        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../lux-lib/resources/test/sample-projects/busted-nlua/");
        let project_root = TempDir::new().unwrap();
        project_root.copy_from(&sample_project, &["**"]).unwrap();
        let workspace = Workspace::from_exact(project_root.path()).unwrap().unwrap();
        let config = config::Builder::new()
            .unwrap()
            .user_tree(Some(workspace.root().join(".lux")))
            .build()
            .unwrap();
        sync_dependencies_if_locked(&workspace, &config, TargetSet::all(&workspace, false))
            .await
            .unwrap();
        Test::new(workspace, &config).run().await.unwrap();
    }
}
