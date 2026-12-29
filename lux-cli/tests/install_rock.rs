// Helper functions here aren't detected as test code by clippy's
// `allow-unwrap-in-tests`, so unwraps must be allowed file-wide.
#![allow(clippy::unwrap_used)]

use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use assert_fs::{
    prelude::{FileWriteStr, PathChild, PathCreateDir},
    TempDir,
};
use lux_lib::{config, lockfile::PinnedState, lua, package, tree::InstallTree};
use zip::write::SimpleFileOptions;

fn lx_bin() -> &'static str {
    env!("CARGO_BIN_EXE_lx")
}

fn test_resource(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../lux-lib/resources/test")
        .join(relative)
}

fn open_tree(tree_dir: &Path, lua_version: lua::Version) -> lux_lib::tree::Tree {
    let config = config::Builder::new()
        .unwrap()
        .lua_version(Some(lua_version.clone()))
        .user_tree(Some(tree_dir.to_path_buf()))
        .build()
        .unwrap();
    config.user_tree(lua_version).unwrap()
}

fn create_packed_rock(path: &Path, pkg_name: &str, version: &str, rockspec: &str) {
    let rockspec_filename = format!("{pkg_name}-{version}.rockspec");
    let manifest = format!(
        r#"rock_manifest = {{
    lua = {{ ["{pkg_name}.lua"] = "0" }},
    ["{rockspec_filename}"] = "0",
}}"#
    );
    let mut buf = Vec::new();
    {
        let mut zip = zip::ZipWriter::new(Cursor::new(&mut buf));
        let options = SimpleFileOptions::default();
        for (entry, content) in [
            (rockspec_filename.as_str(), rockspec.as_bytes()),
            (
                format!("lua/{pkg_name}.lua").as_str(),
                b"return { ok = true }\n".as_slice(),
            ),
            ("rock_manifest", manifest.as_bytes()),
        ] {
            zip.start_file(entry, options).unwrap();
            zip.write_all(content).unwrap();
        }
        zip.finish().unwrap();
    }
    std::fs::write(path, buf).unwrap();
}

fn current_platform() -> String {
    let os = match std::env::consts::OS {
        "macos" => "macosx",
        other => other,
    };
    format!("{os}-{}", std::env::consts::ARCH)
}

fn other_platform() -> &'static str {
    if cfg!(target_os = "windows") {
        "linux-x86_64"
    } else {
        "win32-x86_64"
    }
}

#[test]
fn install_all_rock() {
    let tree_dir = TempDir::new().unwrap();
    let rock = test_resource("sample-project-0.1.0-1.all.rock");

    let output = Command::new(lx_bin())
        .args([
            "--no-progress",
            "--lua-version",
            "5.1",
            "--tree",
            tree_dir.path().to_str().unwrap(),
            "install-rock",
            rock.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "lx install-rock failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let tree = open_tree(tree_dir.path(), lua::Version::Lua51);
    let lockfile = tree.lockfile().unwrap();
    let pkg = lockfile
        .entrypoint(&package::Name::from("sample-project"))
        .expect("sample-project should be recorded as an entrypoint in lux.lock");
    assert_eq!(pkg.version().to_string(), "0.1.0-1");
    assert_eq!(pkg.pinned(), PinnedState::Unpinned);

    let layout = tree.layout_for(pkg.spec());
    assert!(layout.src.join("foo").join("bar.lua").is_file());
    assert!(layout.conf.join("cfg.toml").is_file());
    assert!(layout.rockspec_path().is_file());
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[test]
fn install_binary_rock_without_rebuilding() {
    let tree_dir = TempDir::new().unwrap();
    let rock = test_resource("toml-edit-0.6.0-1.linux-x86_64.rock");

    let output = Command::new(lx_bin())
        .args([
            "--no-progress",
            "--lua-version",
            "5.1",
            "--tree",
            tree_dir.path().to_str().unwrap(),
            "install-rock",
            rock.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "lx install-rock failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let tree = open_tree(tree_dir.path(), lua::Version::Lua51);
    let lockfile = tree.lockfile().unwrap();
    let pkg = lockfile
        .entrypoint(&package::Name::from("toml-edit"))
        .expect("toml-edit should be recorded as an entrypoint in lux.lock");
    assert_eq!(pkg.version().to_string(), "0.6.0-1");

    let layout = tree.layout_for(pkg.spec());
    assert!(layout.lib.join("toml_edit.so").is_file());
    assert!(layout.rockspec_path().is_file());
}

#[test]
fn install_renamed_rock_uses_rockspec_metadata() {
    let tree_dir = TempDir::new().unwrap();
    let work_dir = TempDir::new().unwrap();
    let renamed_rock = work_dir.child("renamed-artifact.rock");
    std::fs::copy(
        test_resource("sample-project-0.1.0-1.all.rock"),
        renamed_rock.path(),
    )
    .unwrap();

    let output = Command::new(lx_bin())
        .args([
            "--no-progress",
            "--lua-version",
            "5.1",
            "--tree",
            tree_dir.path().to_str().unwrap(),
            "install-rock",
            renamed_rock.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "lx install-rock failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let tree = open_tree(tree_dir.path(), lua::Version::Lua51);
    let lockfile = tree.lockfile().unwrap();
    let pkg = lockfile
        .entrypoint(&package::Name::from("sample-project"))
        .expect("sample-project should be parsed from rockspec inside renamed .rock");
    assert_eq!(pkg.version().to_string(), "0.1.0-1");
}

#[test]
fn install_rock_with_pin() {
    let tree_dir = TempDir::new().unwrap();
    let rock = test_resource("sample-project-0.1.0-1.all.rock");

    let output = Command::new(lx_bin())
        .args([
            "--no-progress",
            "--lua-version",
            "5.1",
            "--tree",
            tree_dir.path().to_str().unwrap(),
            "install-rock",
            "--pin",
            rock.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "lx install-rock --pin failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let tree = open_tree(tree_dir.path(), lua::Version::Lua51);
    let lockfile = tree.lockfile().unwrap();
    let pkg = lockfile
        .entrypoint(&package::Name::from("sample-project"))
        .expect("sample-project should be recorded as an entrypoint in lux.lock");
    assert_eq!(pkg.pinned(), PinnedState::Pinned);
}

#[test]
fn install_rock_with_vendored_dependency() {
    let vendor_dir = TempDir::new().unwrap();
    vendor_dir.child("foo@1.0.0-1").create_dir_all().unwrap();
    vendor_dir
        .child("foo-1.0.0-1.rockspec")
        .write_str(
            r#"
            package = 'foo'
            version = '1.0.0-1'
            source = {
                url = 'https://github.com/lumen-oss/luarocks-stub',
            }
        "#,
        )
        .unwrap();

    let work_dir = TempDir::new().unwrap();
    let rock_path = work_dir.child("myrock-1.0.0-1.all.rock");
    create_packed_rock(
        rock_path.path(),
        "myrock",
        "1.0.0-1",
        r#"
rockspec_format = "3.0"
package = "myrock"
version = "1.0.0-1"
source = { url = "https://example.com/myrock.zip" }
dependencies = {
    "lua >= 5.1",
    "foo >= 1.0.0",
}
build = { type = "builtin" }
"#,
    );

    let tree_dir = TempDir::new().unwrap();
    let lua_version = lua::detect::installed_version().unwrap_or(lua::Version::Lua51);
    let output = Command::new(lx_bin())
        .args([
            "--no-progress",
            "--vendor-dir",
            vendor_dir.path().to_str().unwrap(),
            "--lua-version",
            &lua_version.to_string(),
            "--tree",
            tree_dir.path().to_str().unwrap(),
            "install-rock",
            rock_path.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "lx install-rock with vendored dep failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let tree = open_tree(tree_dir.path(), lua_version);
    let lockfile = tree.lockfile().unwrap();
    let pkg = lockfile
        .entrypoint(&package::Name::from("myrock"))
        .expect("myrock should be recorded as an entrypoint in lux.lock");
    assert_eq!(pkg.version().to_string(), "1.0.0-1");
    assert_eq!(pkg.dependencies().len(), 1);
    let dep = lockfile
        .get(pkg.dependencies()[0])
        .expect("foo dependency should be installed in lockfile");
    assert_eq!(dep.name().to_string(), "foo");
    assert_eq!(dep.version().to_string(), "1.0.0-1");

    let layout = tree.layout_for(pkg.spec());
    assert!(layout.src.join("myrock.lua").is_file());
}

#[test]
fn reject_non_rock_path() {
    let tree_dir = TempDir::new().unwrap();
    let rockspec = test_resource("ltui-2.8-2.rockspec");

    let output = Command::new(lx_bin())
        .args([
            "--no-progress",
            "--lua-version",
            "5.1",
            "--tree",
            tree_dir.path().to_str().unwrap(),
            "install-rock",
            rockspec.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("unknown subcommand") && stderr.contains("not a valid .rock"),
        "expected stderr to reject non-.rock path, got:\n{stderr}"
    );
}

#[test]
fn reject_src_rock_path() {
    let tree_dir = TempDir::new().unwrap();
    let src_rock = test_resource("luatest-0.2-1.src.rock");

    let output = Command::new(lx_bin())
        .args([
            "--no-progress",
            "--lua-version",
            "5.1",
            "--tree",
            tree_dir.path().to_str().unwrap(),
            "install-rock",
            src_rock.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        !stderr.contains("unknown subcommand") && stderr.contains("source rocks (.src.rock)"),
        "expected stderr to reject .src.rock path, got:\n{stderr}"
    );
}

#[test]
fn reject_renamed_src_rock_by_contents() {
    let tree_dir = TempDir::new().unwrap();
    let work_dir = TempDir::new().unwrap();
    let renamed = work_dir.child("renamed.rock");
    std::fs::copy(test_resource("luatest-0.2-1.src.rock"), renamed.path()).unwrap();

    let output = Command::new(lx_bin())
        .args([
            "--no-progress",
            "--lua-version",
            "5.1",
            "--tree",
            tree_dir.path().to_str().unwrap(),
            "install-rock",
            renamed.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("source rocks (.src.rock)"),
        "expected stderr to reject renamed source rock by contents, got:\n{stderr}"
    );
}

#[test]
fn install_binary_rock_with_src_rock_filename() {
    let tree_dir = TempDir::new().unwrap();
    let work_dir = TempDir::new().unwrap();
    let misnamed = work_dir.child("something.src.rock");
    std::fs::copy(
        test_resource("sample-project-0.1.0-1.all.rock"),
        misnamed.path(),
    )
    .unwrap();

    let output = Command::new(lx_bin())
        .args([
            "--no-progress",
            "--lua-version",
            "5.1",
            "--tree",
            tree_dir.path().to_str().unwrap(),
            "install-rock",
            misnamed.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "binary rock named .src.rock should be classified by contents and installed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let tree = open_tree(tree_dir.path(), lua::Version::Lua51);
    let lockfile = tree.lockfile().unwrap();
    let pkg = lockfile
        .entrypoint(&package::Name::from("sample-project"))
        .expect("sample-project should be recorded as an entrypoint in lux.lock");
    assert_eq!(pkg.version().to_string(), "0.1.0-1");
}

#[test]
fn install_rock_records_local_source_in_lockfile() {
    let tree_dir = TempDir::new().unwrap();
    let rock = test_resource("sample-project-0.1.0-1.all.rock");

    let output = Command::new(lx_bin())
        .args([
            "--no-progress",
            "--lua-version",
            "5.1",
            "--tree",
            tree_dir.path().to_str().unwrap(),
            "install-rock",
            rock.to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "lx install-rock failed:\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let tree = open_tree(tree_dir.path(), lua::Version::Lua51);
    let lockfile_path = tree.root().join("lux.lock");
    let raw_lockfile = std::fs::read_to_string(&lockfile_path).unwrap();
    assert!(
        !raw_lockfile.contains("file://"),
        "lux.lock should not contain a file:// URL:\n{raw_lockfile}"
    );

    let parsed: serde_json::Value = serde_json::from_str(&raw_lockfile).unwrap();
    let rocks = parsed["rocks"].as_object().unwrap();
    let entry = rocks
        .values()
        .find(|value| value["name"] == "sample-project")
        .expect("sample-project entry should exist in lux.lock");
    assert_eq!(entry["source"], "local");
    assert!(
        entry.get("source_url").is_none(),
        "local binary rock should not record a source_url:\n{entry}"
    );
}

#[test]
fn reject_mismatched_platform_rock() {
    let tree_dir = TempDir::new().unwrap();
    let work_dir = TempDir::new().unwrap();
    let other = other_platform();
    let current = current_platform();
    let mismatched = work_dir.child(format!("sample-project-0.1.0-1.{other}.rock"));
    std::fs::copy(
        test_resource("sample-project-0.1.0-1.all.rock"),
        mismatched.path(),
    )
    .unwrap();

    let output = Command::new(lx_bin())
        .args([
            "--no-progress",
            "--lua-version",
            "5.1",
            "--tree",
            tree_dir.path().to_str().unwrap(),
            "install-rock",
            mismatched.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains(other) && stderr.contains(&current),
        "expected stderr to mention both '{other}' and '{current}', got:\n{stderr}"
    );
}

#[test]
fn install_current_platform_rock() {
    let tree_dir = TempDir::new().unwrap();
    let work_dir = TempDir::new().unwrap();
    let current = current_platform();
    let matching = work_dir.child(format!("sample-project-0.1.0-1.{current}.rock"));
    std::fs::copy(
        test_resource("sample-project-0.1.0-1.all.rock"),
        matching.path(),
    )
    .unwrap();

    let output = Command::new(lx_bin())
        .args([
            "--no-progress",
            "--lua-version",
            "5.1",
            "--tree",
            tree_dir.path().to_str().unwrap(),
            "install-rock",
            matching.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();

    assert!(
        output.status.success(),
        "lx install-rock failed for current platform '{current}':\nstdout: {}\nstderr: {}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );

    let tree = open_tree(tree_dir.path(), lua::Version::Lua51);
    let lockfile = tree.lockfile().unwrap();
    let pkg = lockfile
        .entrypoint(&package::Name::from("sample-project"))
        .expect("sample-project should be recorded as an entrypoint in lux.lock");
    assert_eq!(pkg.version().to_string(), "0.1.0-1");
}
