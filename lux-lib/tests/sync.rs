use assert_fs::{prelude::PathCopy, TempDir};
use flaky_test::flaky_test;
use lux_lib::{
    config,
    drivers::sync::{Sync, SyncMode, TargetSet},
    tree::RockMatches,
    workspace::Workspace,
};
use std::path::PathBuf;

#[flaky_test(tokio, times = 5)]
async fn sync_test_dependencies_empty_project() {
    let sample_project_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("resources/test/sample-projects/busted-with-lockfile/");
    let _ = tokio::fs::remove_dir_all(sample_project_dir.join(".lux")).await;
    let temp_dir = TempDir::new().unwrap();
    temp_dir.copy_from(sample_project_dir, &["**"]).unwrap();
    let workspace = Workspace::from_exact(temp_dir.path()).unwrap().unwrap();
    let config = config::Builder::new().unwrap().build().unwrap();

    let lockfile_content_before_sync =
        String::from_utf8(tokio::fs::read(workspace.lockfile_path()).await.unwrap());

    Sync::new(&workspace, &config)
        .mode(SyncMode::Frozen)
        .targets(TargetSet::all(&workspace, true))
        .validate_integrity(cfg!(not(target_os = "windows")))
        .sync()
        .await
        .unwrap();

    let lockfile_content_after_sync =
        String::from_utf8(tokio::fs::read(workspace.lockfile_path()).await.unwrap());

    if cfg!(not(target_os = "windows")) {
        // Source hashes are different on Windows
        assert_eq!(lockfile_content_before_sync, lockfile_content_after_sync);
    }

    let test_tree = workspace.tree(&config).unwrap().test().unwrap();

    assert!(matches!(
        test_tree
            .match_rocks(&"busted@2.3.0-1".parse().unwrap())
            .unwrap(),
        RockMatches::Single { .. }
    ));
    assert!(matches!(
        test_tree
            .match_rocks(&"penlight@1.15.0-1".parse().unwrap())
            .unwrap(),
        RockMatches::Single { .. }
    ));
    assert!(matches!(
        test_tree
            .match_rocks(&"luafilesystem@1.9.0-1".parse().unwrap())
            .unwrap(),
        RockMatches::Single { .. }
    ));
}

/// non-regression for https://github.com/lumen-oss/lux/issues/1548
#[flaky_test(tokio, times = 5)]
async fn sync_multi_projects_same_dependencies() {
    let sample_project_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("resources/test/sample-projects/multi-project/");
    let _ = tokio::fs::remove_dir_all(sample_project_dir.join(".lux")).await;
    let temp_dir = TempDir::new().unwrap();
    temp_dir.copy_from(sample_project_dir, &["**"]).unwrap();
    let workspace = Workspace::from_exact(temp_dir.path()).unwrap().unwrap();
    let config = config::Builder::new().unwrap().build().unwrap();

    Sync::new(&workspace, &config)
        .mode(SyncMode::Frozen)
        .targets(TargetSet::all(&workspace, true))
        .validate_integrity(cfg!(not(target_os = "windows")))
        .sync()
        .await
        .unwrap();
}

#[cfg(not(target_os = "windows"))]
#[flaky_test(tokio, times = 5)]
async fn sync_clean_install_tree() {
    use lux_lib::lua;

    let sample_project_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("resources/test/sample-projects/dependencies/");
    let _ = tokio::fs::remove_dir_all(sample_project_dir.join(".lux")).await;
    let project_dir = TempDir::new().unwrap();
    project_dir.copy_from(sample_project_dir, &["**"]).unwrap();
    tokio::fs::remove_file(project_dir.join("lux.toml"))
        .await
        .unwrap();
    tokio::fs::write(
        project_dir.join("lux.toml"),
        r#"
package = "sample-project"
version = "0.1.0"
lua = ">=5.1"

[source]
url = "https://github.com/lumen-oss/luarocks-stub"

[dependencies]
fallo = "2.2.0"
"#,
    )
    .await
    .unwrap();
    let workspace_tree = TempDir::new().unwrap();
    let workspace = Workspace::from_exact(project_dir.path()).unwrap().unwrap();
    let lua_version = lua::detect::installed_version().unwrap_or(lua::Version::Lua51);
    let config = config::Builder::new()
        .unwrap()
        .lua_version(Some(lua_version.clone()))
        .workspace_tree(Some(workspace_tree.to_path_buf()))
        .build()
        .unwrap();

    let workspace_lockfile = project_dir.join("lux.lock");

    Sync::new(&workspace, &config)
        .mode(SyncMode::Frozen)
        .targets(TargetSet::all(&workspace, false))
        .validate_integrity(cfg!(not(target_os = "windows")))
        .sync()
        .await
        .unwrap();

    let workspace_lockfile_content_1 = tokio::fs::read_to_string(&workspace_lockfile)
        .await
        .unwrap();

    tokio::fs::remove_dir_all(workspace_tree).await.unwrap();

    Sync::new(&workspace, &config)
        .mode(SyncMode::Frozen)
        .targets(TargetSet::all(&workspace, false))
        .validate_integrity(cfg!(not(target_os = "windows")))
        .sync()
        .await
        .unwrap();

    let workspace_lockfile_content_2 = tokio::fs::read_to_string(&workspace_lockfile)
        .await
        .unwrap();

    assert_eq!(workspace_lockfile_content_1, workspace_lockfile_content_2);
}

/// Non-regression: https://github.com/lumen-oss/lux/issues/1892
#[cfg(not(target_os = "windows"))]
#[flaky_test(tokio, times = 5)]
async fn sync_dependencies_adds_luarocks_build_backend() {
    let sample_project_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("resources/test/sample-projects/luarocks-build-backend/");
    let _ = tokio::fs::remove_dir_all(sample_project_dir.join(".lux")).await;
    let temp_dir = TempDir::new().unwrap();
    temp_dir.copy_from(&sample_project_dir, &["**"]).unwrap();
    let workspace = Workspace::from_exact(temp_dir.path()).unwrap().unwrap();
    let config = config::Builder::new().unwrap().build().unwrap();

    Sync::new(&workspace, &config)
        .mode(SyncMode::Frozen)
        .targets(TargetSet::all(&workspace, false))
        .validate_integrity(cfg!(not(target_os = "windows")))
        .sync()
        .await
        .unwrap();

    let lockfile = tokio::fs::read_to_string(workspace.lockfile_path())
        .await
        .unwrap();
    assert!(
        lockfile.contains("luarocks-build-fennel"),
        "expected the luarocks build backend to be added to the lockfile, got:\n{lockfile}"
    );
}

#[flaky_test(tokio, times = 5)]
async fn sync_ignore_reuses_project_build_after_source_change() {
    use lux_lib::build::BuildBehaviour;
    use lux_lib::hash::HasIntegrity;

    let sample_project_dir =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/test/sample-projects/init/");
    let temp_dir = TempDir::new().unwrap();
    temp_dir.copy_from(sample_project_dir, &["**"]).unwrap();
    let workspace = Workspace::from_exact(temp_dir.path()).unwrap().unwrap();
    let config = config::Builder::new().unwrap().build().unwrap();

    Sync::new(&workspace, &config)
        .mode(SyncMode::Open)
        .targets(TargetSet::all(&workspace, false))
        .behaviour(BuildBehaviour::Ignore)
        .sync()
        .await
        .unwrap();

    let project = workspace.single_member().unwrap();
    let name = project.toml().package().clone();
    tokio::fs::write(project.root().join("src/main.lua"), "print('changed')\n")
        .await
        .unwrap();

    Sync::new(&workspace, &config)
        .mode(SyncMode::Open)
        .targets(TargetSet::all(&workspace, false))
        .behaviour(BuildBehaviour::Ignore)
        .sync()
        .await
        .unwrap();

    let tree = workspace.tree(&config).unwrap();
    let existing = tree
        .regular()
        .lockfile()
        .unwrap()
        .entrypoint(&name)
        .cloned()
        .unwrap();
    let source_hash = project.root().hash().await.unwrap();
    assert_eq!(
        existing.hashes().source, source_hash,
        "a rebuilt project must refresh its lockfile hash, otherwise every later sync misses the cache"
    );
    assert!(tree.regular().is_installed(&existing));

    // The refreshed hash must let this unchanged sync reuse the build.
    Sync::new(&workspace, &config)
        .mode(SyncMode::Open)
        .targets(TargetSet::all(&workspace, false))
        .behaviour(BuildBehaviour::Ignore)
        .sync()
        .await
        .unwrap();
}

/// Non-regression: https://github.com/lumen-oss/lux/issues/1925
#[cfg(target_os = "linux")]
#[flaky_test(tokio, times = 5)]
async fn sync_dependencies_adds_transitive_build_dependencies() {
    let sample_project_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("resources/test/sample-projects/transitive-build-dep/");
    let _ = tokio::fs::remove_dir_all(sample_project_dir.join(".lux")).await;
    let temp_dir = TempDir::new().unwrap();
    temp_dir.copy_from(&sample_project_dir, &["**"]).unwrap();
    let workspace = Workspace::from_exact(temp_dir.path()).unwrap().unwrap();
    let config = config::Builder::new().unwrap().build().unwrap();

    Sync::new(&workspace, &config)
        .mode(SyncMode::Frozen)
        .targets(TargetSet::all(&workspace, false))
        .validate_integrity(cfg!(not(target_os = "windows")))
        .sync()
        .await
        .unwrap();

    let lockfile = tokio::fs::read_to_string(workspace.lockfile_path())
        .await
        .unwrap();
    assert!(
        lockfile.contains("luarocks-build-extended"),
        "expected transitive build dependency to be added to the lockfile, got:\n{lockfile}"
    );
}
