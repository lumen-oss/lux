use std::io::{self, Cursor, Read};

use bon::Builder;
use bytes::Bytes;
use miette::Diagnostic;
use thiserror::Error;
use url::Url;

use crate::{
    build,
    config::Config,
    drivers::{InstallPackages, InstallPackagesError},
    lockfile::{LockedPackage, OptState, PinnedState},
    operations::install,
    package::{self, db::PackageDB},
    pipeline::discover::FoundPackage,
    rockspec::{self, lua::Remote as RemoteRockspec, LuaVersionCompatibility, Rockspec},
    tree::{self, InstallTree},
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
    Install(#[from] Box<InstallPackagesError>),
    #[diagnostic(transparent)]
    Rockspec(#[from] Box<rockspec::lua::Error>),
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

/// Reads the package rockspec from a packed `.rock` archive.
///
/// The package name and version come from the rockspec, not from the archive
/// file name. Only a rockspec at the archive root is accepted.
pub fn read_packed_rockspec(bytes: &[u8]) -> Result<RemoteRockspec, Error> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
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
        if !name.ends_with(".rockspec") {
            continue;
        }
        if rockspec_index.is_some() {
            return Err(Error::MultipleRockspecs);
        }
        rockspec_index = Some(index);
    }
    let index = rockspec_index.ok_or(Error::RockspecNotFound)?;
    let mut file = zip.by_index(index)?;
    let mut content = String::new();
    file.read_to_string(&mut content)
        .map_err(Error::RockspecRead)?;
    Ok(RemoteRockspec::new(&content)?)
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
pub struct InstallRock<'a, T>
where
    T: InstallTree,
{
    rockspec: RemoteRockspec,

    rock_bytes: Vec<u8>,

    /// `file://` URL of the packed rock, recorded as the package source.
    source_url: Url,

    pin: PinnedState,

    config: &'a Config,

    tree: &'a T,
}

impl<
        T: InstallTree + Sync + Send + Clone + 'static,
        State: install_rock_builder::State + install_rock_builder::IsComplete,
    > InstallRockBuilder<'_, T, State>
{
    pub async fn install(self) -> Result<LockedPackage, Error> {
        let args = self._build();
        let rockspec = args.rockspec;
        let pin = args.pin;
        let config = args.config;
        let tree = args.tree;

        rockspec.lua_version_matches(config)?;

        let name = rockspec.package().clone();
        let root =
            FoundPackage::from_packed_rock(rockspec, Bytes::from(args.rock_bytes), args.source_url);
        let package_db = PackageDB::from_config(config).await?.with_local(vec![root]);

        let install_spec = install::Spec::new(
            package::Req::from(name.clone()),
            tree::EntryType::Entrypoint,
        )
        .build_behaviour(build::Behaviour::Force)
        .pin(pin)
        .opt(OptState::Required)
        .build();

        InstallPackages::new(config, tree)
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
