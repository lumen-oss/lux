use std::{
    io::{self, Cursor, Read},
    path::{Path, PathBuf},
};

use bon::Builder;
use bytes::Bytes;
use miette::Diagnostic;
use thiserror::Error;

use crate::{
    build,
    config::Config,
    drivers::{InstallPackages, InstallPackagesError},
    fs,
    lockfile::{LockedPackage, OptState, PinnedState},
    luarocks,
    operations::install,
    package::{self, db::PackageDB},
    pipeline::discover::FoundPackage,
    rockspec::{self, LuaVersionCompatibility, Rockspec},
    tree,
};

const KNOWN_PLATFORM_OS: &[&str] = &[
    "linux",
    "macosx",
    "macos",
    "darwin",
    "windows",
    "win32",
    "mingw32",
    "cygwin",
    "freebsd",
    "openbsd",
    "netbsd",
    "dragonfly",
    "solaris",
    "sunos",
    "aix",
    "haiku",
    "android",
    "ios",
];

const KNOWN_PLATFORM_ARCH: &[&str] = &[
    "x86_64",
    "x86",
    "i386",
    "i686",
    "amd64",
    "aarch64",
    "arm64",
    "arm",
    "armv6l",
    "armv7l",
    "riscv32",
    "riscv64",
    "powerpc",
    "powerpc64",
    "powerpc64le",
    "ppc",
    "ppc64",
    "ppc64le",
    "s390x",
    "mips",
    "mips64",
    "mipsel",
    "mips64el",
    "loongarch64",
    "sparc",
    "sparc64",
    "wasm32",
];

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
    #[error(
        "source rocks (.src.rock) are not prebuilt and cannot be installed with `install-rock`"
    )]
    #[diagnostic(help(
        "a packed binary rock must contain a `rock_manifest` file at the archive root"
    ))]
    SourceRock,
    #[error(
        "rock was built for platform '{rock_platform}', which does not match the current platform '{current_platform}'"
    )]
    PlatformMismatch {
        rock_platform: String,
        current_platform: String,
    },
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

/// Validates that the packed rock's target platform suffix, if present and
/// recognizable, matches the current platform.
fn validate_platform(path: &Path) -> Result<(), Error> {
    let Some(file_name) = path.file_name().and_then(|name| name.to_str()) else {
        return Ok(());
    };
    let Some(stem) = file_name.strip_suffix(".rock") else {
        return Ok(());
    };
    let Some((_, suffix)) = stem.rsplit_once('.') else {
        return Ok(());
    };
    if suffix == "all" {
        return Ok(());
    }
    let current_platform = luarocks::current_platform_luarocks_identifier();
    if suffix == current_platform {
        return Ok(());
    }
    if is_platform_identifier(suffix) {
        return Err(Error::PlatformMismatch {
            rock_platform: suffix.to_string(),
            current_platform,
        });
    }
    Ok(())
}

fn is_platform_identifier(suffix: &str) -> bool {
    let Some((os, arch)) = suffix.split_once('-') else {
        return false;
    };
    KNOWN_PLATFORM_OS.contains(&os) && KNOWN_PLATFORM_ARCH.contains(&arch)
}

/// Reads the package rockspec from a packed binary `.rock` archive.
///
/// The package name and version come from the rockspec, not from the archive
/// file name. Only a packed binary rock (containing a root `rock_manifest`)
/// with a single rockspec at the archive root is accepted.
fn read_packed_rockspec(bytes: &[u8]) -> Result<rockspec::lua::Remote, Error> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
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
        return Err(Error::SourceRock);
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

/// Installs a packed rock into a [`Tree`] without building it.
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

        validate_platform(&rock_path)?;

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

    use zip::write::SimpleFileOptions;

    use super::*;

    fn test_resource(relative: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test")
            .join(relative)
    }

    fn zip_with_entries(entries: &[(&str, &[u8])]) -> Vec<u8> {
        let mut buf = Vec::new();
        {
            let mut zip = zip::ZipWriter::new(Cursor::new(&mut buf));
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
            Err(Error::SourceRock)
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

    #[test]
    fn validate_platform_accepts_all_current_and_renamed() {
        let current = luarocks::current_platform_luarocks_identifier();
        assert!(validate_platform(Path::new("foo-1.0-1.all.rock")).is_ok());
        assert!(validate_platform(Path::new(&format!("foo-1.0-1.{current}.rock"))).is_ok());
        assert!(validate_platform(Path::new("renamed-artifact.rock")).is_ok());
        assert!(validate_platform(Path::new("something.src.rock")).is_ok());
        assert!(validate_platform(Path::new("foo-0.1.0-1.rock")).is_ok());
    }

    #[test]
    fn validate_platform_rejects_other_platform() {
        let current = luarocks::current_platform_luarocks_identifier();
        let other = if current == "win32-x86_64" {
            "linux-x86_64"
        } else {
            "win32-x86_64"
        };
        let path = PathBuf::from(format!("sample-project-0.1.0-1.{other}.rock"));
        let err = validate_platform(&path).unwrap_err();
        assert!(matches!(
            err,
            Error::PlatformMismatch {
                ref rock_platform,
                ref current_platform,
            } if rock_platform == other && current_platform == &current
        ));
    }
}
