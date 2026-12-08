use clap::Args;
use itertools::Itertools;
use lux_lib::package;
use lux_lib::{
    config::Config, drivers::sync::TargetSet, rockspec::dependency, workspace::Workspace,
};

use miette::{IntoDiagnostic, Result};

use crate::workspace::sync_dependencies_if_locked;

#[derive(Args)]
pub struct Remove {
    /// Package or list of packages to remove from the dependencies.
    depencencies: Vec<package::Name>,

    /// Remove a development dependency.
    /// Also called `dev`.
    #[arg(short, long, alias = "dev", visible_short_aliases = ['d', 'b'])]
    build: Option<Vec<package::Name>>,

    /// Remove a test dependency.
    #[arg(short, long)]
    test: Option<Vec<package::Name>>,

    /// Package to remove from.
    #[arg(short, long, visible_short_alias = 'p')]
    pub(crate) package: Option<package::Name>,
}

pub async fn remove(data: Remove, config: Config) -> Result<()> {
    let mut workspace = Workspace::current_or_err().into_diagnostic()?;

    let project = workspace.single_member_or_select_mut(&data.package)?;

    if !data.depencencies.is_empty() {
        project
            .remove(dependency::Kind::Regular(
                data.depencencies.iter().collect_vec(),
            ))
            .await?;
    }

    let build_packages = data.build.unwrap_or_default();
    if !build_packages.is_empty() {
        project
            .remove(dependency::Kind::Build(build_packages.iter().collect_vec()))
            .await?;
    }

    let test_packages = data.test.unwrap_or_default();
    if !test_packages.is_empty() {
        project
            .remove(dependency::Kind::Test(test_packages.iter().collect_vec()))
            .await?;
    }

    sync_dependencies_if_locked(&workspace, &config, TargetSet::all(&workspace, true)).await?;
    Ok(())
}

#[cfg(all(test, feature = "impure_tests"))]
mod tests {
    use assert_fs::{prelude::PathCopy, TempDir};
    use flaky_test::flaky_test;
    use lux_lib::{config, drivers::sync::TargetSet, workspace::Workspace};
    use serial_test::serial;
    use std::path::PathBuf;
    use walkdir::WalkDir;

    use super::*;
    use crate::workspace::sync_dependencies_if_locked;

    #[serial]
    #[flaky_test(tokio, times = 5)]
    async fn test_remove_test_dependency_prunes_lockfile_and_test_tree() {
        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../lux-lib/resources/test/sample-projects/busted/");
        let project_root = TempDir::new().unwrap();
        project_root.copy_from(&sample_project, &["**"]).unwrap();
        let lux_toml = project_root.path().join("lux.toml");
        let mut toml = tokio::fs::read_to_string(&lux_toml).await.unwrap();
        toml.push_str("\n[test_dependencies]\nlua-quickcheck = \"0.2-4\"\n");
        tokio::fs::write(&lux_toml, toml).await.unwrap();

        let workspace = Workspace::from_exact(project_root.path()).unwrap().unwrap();
        let config = config::Builder::new()
            .unwrap()
            .user_tree(Some(project_root.path().join(".lux")))
            .build()
            .unwrap();
        sync_dependencies_if_locked(&workspace, &config, TargetSet::all(&workspace, true))
            .await
            .unwrap();
        let lockfile = tokio::fs::read_to_string(project_root.path().join("lux.lock"))
            .await
            .unwrap();
        assert!(lockfile.contains("lua-quickcheck"));

        let cwd = std::env::current_dir().unwrap();
        std::env::set_current_dir(project_root.path()).unwrap();
        let result = remove(
            Remove {
                depencencies: vec![],
                build: None,
                test: Some(vec![package::Name::new("lua-quickcheck".into())]),
                package: None,
            },
            config,
        )
        .await;
        std::env::set_current_dir(cwd).unwrap();
        result.unwrap();

        let lockfile = tokio::fs::read_to_string(project_root.path().join("lux.lock"))
            .await
            .unwrap();
        assert!(!lockfile.contains("lua-quickcheck"));
        let test_tree_contains_package = WalkDir::new(project_root.path().join(".lux"))
            .into_iter()
            .filter_map(Result::ok)
            .any(|entry| {
                entry
                    .file_name()
                    .to_string_lossy()
                    .contains("lua-quickcheck")
            });
        assert!(!test_tree_contains_package);
    }
}
