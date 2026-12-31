use std::{
    io::{self, Cursor, Read},
    path::PathBuf,
};

use bon::Builder;
use bytes::Bytes;
use miette::Diagnostic;
use thiserror::Error;
use zip::ZipArchive;

use crate::{
    build,
    config::Config,
    drivers::{InstallPackages, InstallPackagesError},
    fs,
    lockfile::{LockedPackage, OptState, PinnedState},
    operations::install,
    package::{self, db::PackageDB},
    pipeline::discover::FoundPackage,
    rockspec::{self, LuaVersionCompatibility, Rockspec},
    tree,
};

#[derive(Debug, Error, Diagnostic)]
#[error(transparent)]
#[non_exhaustive]
pub enum Error {
    #[diagnostic(transparent)]
    LuaVersion(#[from] rockspec::Error),
    #[diagnostic(transparent)]
    PackageDB(#[from] package::db::Error),
    #[diagnostic(transparent)]
    Tree(#[from] tree::Error),
    #[diagnostic(transparent)]
    Fs(#[from] fs::Error),
    #[diagnostic(transparent)]
    Install(#[from] Box<InstallPackagesError>),
    #[diagnostic(transparent)]
    Rockspec(#[from] Box<rockspec::lua::Error>),
    #[error("provided path '{}' is not a valid .rock", .0.display())]
    InvalidRockPath(PathBuf),
    #[error("not a prebuilt rock")]
    #[diagnostic(help(
        "make sure you are installing a valid prebuilt binary rock that was created using `lx pack` or `luarocks pack`"
    ))]
    NotABinaryRock,
    #[error("failed to read packed rock")]
    Zip(#[from] zip::result::ZipError),
    #[error("failed to read the rockspec from the packed rock")]
    RockspecRead(#[source] io::Error),
    #[error("packed rock does not contain a rockspec")]
    #[diagnostic(help(
        "a packed rock must contain a `<name>-<version>.rockspec` at the archive root"
    ))]
    RockspecNotFound,
    #[error("packed rock contains more than one rockspec at the archive root")]
    #[diagnostic(help(
        "make sure you are installing a valid prebuilt binary rock that was created using `lx pack` or `luarocks pack`"
    ))]
    MultipleRockspecs,
    #[error("package '{0}' was not installed")]
    PackageNotInstalled(package::Name),
}

impl From<InstallPackagesError> for Error {
    fn from(source: InstallPackagesError) -> Self {
        Self::Install(Box::new(source))
    }
}

impl From<rockspec::lua::Error> for Error {
    fn from(source: rockspec::lua::Error) -> Self {
        Self::Rockspec(Box::new(source))
    }
}

fn read_packed_rockspec(bytes: &[u8]) -> Result<rockspec::lua::Remote, Error> {
    let mut zip = ZipArchive::new(Cursor::new(bytes))?;
    let mut has_rock_manifest = false;
    let mut rockspec_index = None;
    for index in 0..zip.len() {
        let file = zip.by_index(index)?;
        if file.is_dir() {
            continue;
        }
        let name = file.name()?;
        let Some(name) = root_file_name(name.as_ref()) else {
            continue;
        };
        if name == "rock_manifest" {
            has_rock_manifest = true;
            continue;
        }
        if !name.ends_with(".rockspec") {
            continue;
        }
        if rockspec_index.is_some() {
            return Err(Error::MultipleRockspecs);
        }
        rockspec_index = Some(index);
    }
    if !has_rock_manifest {
        return Err(Error::NotABinaryRock);
    }
    let index = rockspec_index.ok_or(Error::RockspecNotFound)?;
    let mut file = zip.by_index(index)?;
    let mut content = String::new();
    file.read_to_string(&mut content)
        .map_err(Error::RockspecRead)?;
    Ok(rockspec::lua::Remote::new(&content)?)
}

fn root_file_name(name: &str) -> Option<&str> {
    let name = name.trim_start_matches("./");
    if name.is_empty() || name.ends_with('/') || name.ends_with('\\') {
        return None;
    }
    if name.contains('/') || name.contains('\\') {
        return None;
    }
    Some(name)
}

/// Installs a packed rock into a [`Tree`].
#[derive(Builder)]
#[builder(start_fn = new, finish_fn(name = _build, vis = ""))]
pub struct InstallRock<'a> {
    #[builder(into)]
    rock_path: PathBuf,

    #[builder(default)]
    pin: PinnedState,

    config: &'a Config,
}

impl<State: install_rock_builder::State + install_rock_builder::IsComplete>
    InstallRockBuilder<'_, State>
{
    pub async fn install(self) -> Result<LockedPackage, Error> {
        let args = self._build();
        let rock_path = args.rock_path;
        let pin = args.pin;
        let config = args.config;

        if rock_path
            .extension()
            .map(|ext| ext != "rock")
            .unwrap_or(true)
        {
            return Err(Error::InvalidRockPath(rock_path));
        }

        let rock_bytes = fs::tokio::read(&rock_path).await?;
        let rockspec = read_packed_rockspec(&rock_bytes)?;
        let lua_version = rockspec.lua_version_matches(config)?;
        let tree = config.user_tree(lua_version)?;

        let name = rockspec.package().clone();
        let root = FoundPackage::from_packed_rock(rockspec, Bytes::from(rock_bytes));
        let package_db = PackageDB::from_config(config).await?.with_local(vec![root]);

        let install_spec = install::Spec::new(
            package::Req::from(name.clone()),
            tree::EntryType::Entrypoint,
        )
        .build_behaviour(build::Behaviour::Force)
        .pin(pin)
        .opt(OptState::Required)
        .build();

        InstallPackages::new(config, &tree)
            .package_db(package_db)
            .package(install_spec)
            .install()
            .await?
            .0
            .into_iter()
            .find(|package| package.name() == &name)
            .ok_or(Error::PackageNotInstalled(name))
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::path::Path;

    use assert_fs::prelude::{FileWriteStr, PathChild, PathCreateDir};
    use assert_fs::TempDir;
    use zip::{write::SimpleFileOptions, ZipWriter};

    use super::*;
    use crate::{config, lua, remote, tree::InstallTree};

    fn test_resource(relative: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test")
            .join(relative)
    }

    fn zip_with_entries(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut zip = ZipWriter::new(Cursor::new(&mut buf));
            let options = SimpleFileOptions::default();
            for (name, content) in entries {
                zip.start_file(*name, options)
                    .expect("failed to start zip entry");
                zip.write_all(content).expect("failed to write zip entry");
            }
            zip.finish().expect("failed to finish zip");
        }
        buf
    }

    fn create_packed_rock(path: &Path, pkg_name: &str, version: &str, rockspec: &str) {
        let rockspec_filename = format!("{pkg_name}-{version}.rockspec");
        let lua_file = format!("lua/{pkg_name}.lua");
        let manifest = format!(
            r#"rock_manifest = {{
    lua = {{ ["{pkg_name}.lua"] = "0" }},
    ["{rockspec_filename}"] = "0",
}}"#
        );
        let mut buf = Vec::new();
        {
            let mut zip = ZipWriter::new(Cursor::new(&mut buf));
            let options = SimpleFileOptions::default();
            for (entry, content) in [
                (rockspec_filename.as_str(), rockspec.as_bytes()),
                (lua_file.as_str(), b"return { ok = true }\n".as_slice()),
                ("rock_manifest", manifest.as_bytes()),
            ] {
                zip.start_file(entry, options).unwrap();
                zip.write_all(content).unwrap();
            }
            zip.finish().unwrap();
        }
        std::fs::write(path, buf).unwrap();
    }

    fn config_for(tree_dir: &Path) -> Config {
        let lua_version = lua::detect::installed_version().or(Some(lua::Version::Lua51));
        config::Builder::new()
            .unwrap()
            .lua_version(lua_version)
            .user_tree(Some(tree_dir.to_path_buf()))
            .build()
            .unwrap()
    }

    #[test]
    fn read_packed_rockspec_accepts_binary_rock() {
        let bytes = std::fs::read(test_resource("sample-project-0.1.0-1.all.rock")).unwrap();
        let rockspec = read_packed_rockspec(&bytes).unwrap();
        assert_eq!(rockspec.package().to_string(), "sample-project");
        assert_eq!(rockspec.version().to_string(), "0.1.0-1");
    }

    #[test]
    fn read_packed_rockspec_rejects_source_rock_without_manifest() {
        let bytes = std::fs::read(test_resource("luatest-0.2-1.src.rock")).unwrap();
        assert!(matches!(
            read_packed_rockspec(&bytes),
            Err(Error::NotABinaryRock)
        ));
    }

    #[test]
    fn read_packed_rockspec_rejects_missing_and_multiple_rockspecs() {
        let missing = zip_with_entries(&[("rock_manifest", b"rock_manifest = {}")]);
        assert!(matches!(
            read_packed_rockspec(&missing),
            Err(Error::RockspecNotFound)
        ));

        let multiple = zip_with_entries(&[
            ("rock_manifest", b"rock_manifest = {}"),
            ("a-1.0-1.rockspec", b""),
            ("b-1.0-1.rockspec", b""),
        ]);
        assert!(matches!(
            read_packed_rockspec(&multiple),
            Err(Error::MultipleRockspecs)
        ));
    }

    #[tokio::test]
    async fn install_all_rock() {
        let tree_dir = TempDir::new().unwrap();
        let config = config_for(tree_dir.path());
        InstallRock::new()
            .rock_path(test_resource("sample-project-0.1.0-1.all.rock"))
            .config(&config)
            .install()
            .await
            .unwrap();

        let tree = config
            .user_tree(config.lua_version().unwrap().clone())
            .unwrap();
        let lockfile = tree.lockfile().unwrap();
        let pkg = lockfile
            .entrypoint(&package::Name::from("sample-project"))
            .unwrap();
        assert_eq!(pkg.version().to_string(), "0.1.0-1");
        assert_eq!(pkg.source(), &remote::package::Source::Local);
        assert!(pkg.source_url().is_none());

        let layout = tree.layout_for(pkg.spec());
        assert!(layout.src.join("foo").join("bar.lua").is_file());
        assert!(layout.conf.join("cfg.toml").is_file());
        assert!(layout.rockspec_path().is_file());
    }

    #[tokio::test]
    async fn install_renamed_rock_uses_rockspec_metadata() {
        let tree_dir = TempDir::new().unwrap();
        let work_dir = TempDir::new().unwrap();
        let renamed_rock = work_dir.child("renamed-artifact.rock");
        std::fs::copy(
            test_resource("sample-project-0.1.0-1.all.rock"),
            renamed_rock.path(),
        )
        .unwrap();

        let config = config_for(tree_dir.path());
        InstallRock::new()
            .rock_path(renamed_rock.path())
            .config(&config)
            .install()
            .await
            .unwrap();

        let tree = config
            .user_tree(config.lua_version().unwrap().clone())
            .unwrap();
        let lockfile = tree.lockfile().unwrap();
        let pkg = lockfile
            .entrypoint(&package::Name::from("sample-project"))
            .unwrap();
        assert_eq!(pkg.version().to_string(), "0.1.0-1");
    }

    #[tokio::test]
    async fn install_rock_with_vendored_dependency() {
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
        let lua_version = lua::detect::installed_version().or(Some(lua::Version::Lua51));
        let config = config::Builder::new()
            .unwrap()
            .lua_version(lua_version)
            .user_tree(Some(tree_dir.to_path_buf()))
            .vendor_dir(Some(vendor_dir.path().to_path_buf()))
            .build()
            .unwrap();
        InstallRock::new()
            .rock_path(rock_path.path())
            .config(&config)
            .install()
            .await
            .unwrap();

        let tree = config
            .user_tree(config.lua_version().unwrap().clone())
            .unwrap();
        let lockfile = tree.lockfile().unwrap();
        let pkg = lockfile.entrypoint(&package::Name::from("myrock")).unwrap();
        assert_eq!(pkg.version().to_string(), "1.0.0-1");
        assert_eq!(pkg.dependencies().len(), 1);
        let dep = lockfile.get(pkg.dependencies()[0]).unwrap();
        assert_eq!(dep.name().to_string(), "foo");
        assert_eq!(dep.version().to_string(), "1.0.0-1");

        let layout = tree.layout_for(pkg.spec());
        assert!(layout.src.join("myrock.lua").is_file());
    }

    #[tokio::test]
    async fn reject_renamed_src_rock_by_contents() {
        let tree_dir = TempDir::new().unwrap();
        let work_dir = TempDir::new().unwrap();
        let renamed = work_dir.child("renamed.rock");
        std::fs::copy(test_resource("luatest-0.2-1.src.rock"), renamed.path()).unwrap();

        let config = config_for(tree_dir.path());
        let err = InstallRock::new()
            .rock_path(renamed.path())
            .config(&config)
            .install()
            .await
            .unwrap_err();
        assert!(matches!(err, Error::NotABinaryRock));
    }
}
