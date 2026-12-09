use assert_fs::TempDir;
use flaky_test::flaky_test;
use itertools::Itertools;
use lux_lib::package;
use lux_lib::{
    build, config,
    drivers::InstallPackages,
    git, lua,
    operations::{self, install},
    package::db::PackageDB,
    rockspec,
    tree::{EntryType, InstallTree},
};
use std::path::PathBuf;
use walkdir::WalkDir;

#[cfg(not(target_env = "msvc"))]
use serial_test::serial;

#[flaky_test(tokio, times = 5)]
async fn install_git_package() {
    let install_spec =
        install::Spec::new("rustaceanvim@6.0.3".parse().unwrap(), EntryType::Entrypoint)
            .source(rockspec::source::Spec::Git(git::Source {
                url: "https://github.com/mrcjkb/rustaceanvim.git"
                    .parse()
                    .unwrap(),
                git_ref: Some(git::Ref::Tag("v6.0.3".into())),
            }))
            .build_behaviour(build::Behaviour::Force)
            .build();
    test_install(install_spec).await
}

// http 0.4 has an http-0.4-0.all.rock packed rock on luarocks.org
#[flaky_test(tokio, times = 5)]
#[serial]
#[cfg(not(target_env = "msvc"))] // http has dependencies that are not supported on Windows
async fn install_http_package() {
    if lua::detect::installed_version() == Some(lua::Version::Lua55) {
        println!("http is not supported on Lua 5.5 yet! Skipping...");
        // FIXME: http-0.4-0 depends on bit32, which has no Lua 5.5 rock.
        // See https://github.com/daurnimator/lua-http/issues/245
        return;
    }
    let cflags = std::env::var("CFLAGS").unwrap_or_default();
    // See https://github.com/wahern/luaossl/issues/220#issuecomment-3401472124
    std::env::set_var("CFLAGS", "-Wno-error=incompatible-pointer-types");
    let install_spec = install::Spec::new("http@0.4-0".parse().unwrap(), EntryType::Entrypoint)
        .build_behaviour(build::Behaviour::Force)
        .build();
    test_install(install_spec).await;
    std::env::set_var("CFLAGS", cflags);
}

#[flaky_test(tokio, times = 5)]
async fn install_and_use_luafilesystem() {
    install_and_use("luafilesystem@1.9.0".parse().unwrap(), "lfs").await
}

#[flaky_test(tokio, times = 5)]
async fn install_and_use_toml_edit() {
    install_and_use("toml-edit@0.7.0".parse().unwrap(), "toml_edit").await
}

#[cfg(test)]
async fn install_and_use(package: package::Req, module_name: &str) {
    let install_spec = install::Spec::new(package, EntryType::Entrypoint)
        .build_behaviour(build::Behaviour::Force)
        .build();
    let dir = TempDir::new().unwrap();
    let lua_version = lua::detect::installed_version().or(Some(lua::Version::Lua51));

    let config = config::Builder::new()
        .unwrap()
        .user_tree(Some(dir.to_path_buf()))
        .lua_version(lua_version)
        .build()
        .unwrap();

    let tree = config
        .user_tree(lua::Version::from(&config).unwrap().clone())
        .unwrap();
    let installed = InstallPackages::new(&config, &tree)
        .package(install_spec)
        .package_db(PackageDB::from_config(&config).await.unwrap())
        .install()
        .await
        .unwrap()
        .0;
    assert!(!installed.is_empty());

    operations::Exec::new("lua", None, &config)
        .arg("-e")
        .arg(format!("require('{module_name}')"))
        .exec()
        .await
        .unwrap()
}

// See https://github.com/lumen-oss/lux/issues/1106
#[flaky_test(tokio, times = 5)]
async fn no_build_artifacts_in_cwd() {
    let cwd = std::env::current_dir().unwrap();
    let cwd_content_before_install = WalkDir::new(&cwd)
        .into_iter()
        .filter_map(Result::ok)
        .map(|entry| entry.into_path())
        .collect_vec();
    let install_spec = install::Spec::new(
        "luafilesystem@1.9.0".parse().unwrap(),
        EntryType::Entrypoint,
    )
    .build_behaviour(build::Behaviour::Force)
    .build();
    test_install(install_spec).await;
    let build_artifacts = WalkDir::new(&cwd)
        .into_iter()
        .filter_map(Result::ok)
        .map(|entry| entry.into_path())
        .filter(|file| !cwd_content_before_install.contains(file))
        .collect_vec();
    assert_eq!(build_artifacts, vec![] as Vec<PathBuf>)
}

#[tokio::test]
async fn failed_install_rolls_back_the_tree() {
    let projects = TempDir::new().unwrap();
    let foo = projects.path().join("foo");
    let bar = projects.path().join("bar");
    std::fs::create_dir_all(foo.join("lua")).unwrap();
    std::fs::create_dir_all(&bar).unwrap();
    std::fs::write(foo.join("lua/tx_foo.lua"), "return {}").unwrap();

    std::fs::write(
        foo.join("lux.toml"),
        r#"
package = "tx-foo"
version = "1.0.0"
lua = ">=5.1"

[build]
type = "builtin"

[build.modules]
"tx_foo" = "lua/tx_foo.lua"
"#,
    )
    .unwrap();

    std::fs::write(
        bar.join("lux.toml"),
        r#"
package = "tx-bar"
version = "1.0.0"
lua = ">=5.1"

[build_dependencies.tx-foo]
path = "../foo"
version = "1.0.0"

[build]
type = "command"
build_command = "exit 1"
"#,
    )
    .unwrap();

    let tree_dir = TempDir::new().unwrap();
    let lua_version = lua::detect::installed_version().or(Some(lua::Version::Lua51));
    let config = config::Builder::new()
        .unwrap()
        .user_tree(Some(tree_dir.to_path_buf()))
        .lua_version(lua_version)
        .no_progress(Some(true))
        .build()
        .unwrap();
    let tree = config
        .user_tree(lua::Version::from(&config).unwrap().clone())
        .unwrap();

    let install_spec = install::Spec::new("tx-bar@1.0.0".parse().unwrap(), EntryType::Entrypoint)
        .source(rockspec::source::Spec::File(bar))
        .build_behaviour(build::Behaviour::Force)
        .build();
    let err = match InstallPackages::new(&config, &tree)
        .package(install_spec)
        .package_db(PackageDB::from_config(&config).await.unwrap())
        .install()
        .await
    {
        Ok(_) => panic!("install should have failed"),
        Err(err) => err,
    };

    let err = format!("{err:?}");
    assert!(
        err.contains("exit 1"),
        "the install should fail in tx-bar's build command, got: {err}"
    );
    assert!(
        tree.list().unwrap().is_empty(),
        "the failed install left packages in the tree lockfile"
    );
    let build_tree = tree.build_tree(&config).unwrap();
    assert!(
        build_tree.list().unwrap().is_empty(),
        "the failed install left build dependencies in the build tree lockfile"
    );
    for suffix in [".tx", ".tx-ok"] {
        let marker = PathBuf::from(format!("{}{suffix}", tree.root().display()));
        assert!(
            !marker.exists(),
            "transaction marker left behind: {marker:?}"
        );
    }
}

#[cfg(test)]
async fn test_install(install_spec: install::Spec) {
    let dir = TempDir::new().unwrap();
    let lua_version = lua::detect::installed_version().or(Some(lua::Version::Lua51));

    let config = config::Builder::new()
        .unwrap()
        .user_tree(Some(dir.to_path_buf()))
        .lua_version(lua_version)
        .build()
        .unwrap();

    let tree = config
        .user_tree(lua::Version::from(&config).unwrap().clone())
        .unwrap();
    let installed = InstallPackages::new(&config, &tree)
        .package(install_spec)
        .package_db(PackageDB::from_config(&config).await.unwrap())
        .install()
        .await
        .unwrap()
        .0;
    assert!(!installed.is_empty());
}
