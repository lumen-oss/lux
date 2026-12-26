use crate::package;
use itertools::Itertools;
use miette::{Diagnostic, NamedSource, SourceSpan};
use path_slash::PathBufExt;
use std::{
    io,
    path::{Path, PathBuf},
    str::FromStr,
};
use thiserror::Error;
use toml_edit::{DocumentMut, Item};

use crate::{fs, lockfile::OptState};

use crate::lockfile::PinnedState;
use crate::{
    config::Config,
    git::{self, utils::SemVerTagOrSha},
    lua,
    package::db::PackageDB,
    rockspec::{self, dependency, lua_dependency, LuaVersionCompatibility},
};

pub mod lockfile;
pub use lockfile::Lockfile;

/// The file name of a project manifest.
pub const TOML_FILE_NAME: &str = "lux.toml";

/// The file name of an optional extra rockspec that extends the project manifest.
const EXTRA_ROCKSPEC_FILE_NAME: &str = "extra.rockspec";

/// A wrapper around [`toml::de::Error`] plus the original source code and the byte range where the
/// error occurred so that `miette` can render the failure with line numbers and context.
#[derive(Debug, Error, Diagnostic)]
#[error("{message}", message = _inner.message())]
#[diagnostic(
    code(lux_lib::toml::deserialize),
    help("check that the file is valid TOML and matches the expected schema"),
    url("https://lux.lumen-labs.org/reference/lux-toml")
)]
pub struct TomlDeError {
    #[source]
    _inner: Box<toml::de::Error>,
    #[source_code]
    src: NamedSource<String>,
    #[label("here")]
    span: SourceSpan,
}

impl TomlDeError {
    pub fn new(name: &str, src: &str, inner: toml::de::Error) -> Self {
        let src = NamedSource::new(name, src.to_string());
        let span = inner.span().unwrap_or(0..0).into();
        Self {
            _inner: Box::new(inner),
            src,
            span,
        }
    }

    pub fn inner(&self) -> &toml::de::Error {
        &self._inner
    }
}

pub(crate) fn parse_toml<T>(name: &str, src: &str) -> Result<T, TomlDeError>
where
    T: serde::de::DeserializeOwned,
{
    toml::from_str(src).map_err(|e| TomlDeError::new(name, src, e))
}

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
#[error(transparent)]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Fs(#[from] fs::Error),
    #[diagnostic(transparent)]
    Project(#[from] rockspec::toml::Error),
    #[diagnostic(transparent)]
    Toml(#[from] TomlDeError),
    #[error("error when parsing 'extra.rockspec'")]
    #[diagnostic(forward(0))]
    Rockspec(#[from] rockspec::lua::partial::Error),
}

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
#[error(transparent)]
pub enum IntoLocalRockspecError {
    TomlValidation(Box<rockspec::toml::Error>),
    Rockspec(Box<rockspec::Error>),
}

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
#[error(transparent)]
pub enum IntoRemoteRockspecError {
    RocksTomlValidationError(Box<rockspec::toml::Error>),
    Rockspec(Box<rockspec::Error>),
}

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
pub enum EditError {
    #[error(transparent)]
    Io(#[from] tokio::io::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Fs(#[from] fs::Error),
    #[error(transparent)]
    Toml(#[from] toml_edit::TomlError),
    #[error("error parsing {TOML_FILE_NAME} after edit. This is probably a bug.")]
    #[diagnostic(forward(0))]
    TomlDe(#[from] TomlDeError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Git(#[from] git::Error),
    #[error("unable to query latest version for '{0}'")]
    #[diagnostic(help("check your server config and ensure the package has been published"))]
    LatestVersionNotFound(package::Name),
    #[error("package '{0}' not found in dependencies")]
    #[diagnostic(help("only packages listed in the project manifest can be removed"))]
    PackageNotFound(package::Name),
    #[error("expected field to be a value, but got '{0}'")]
    #[diagnostic(
        help("ensure your {TOML_FILE_NAME} matches the specification"),
        url("https://lux.lumen-labs.org/reference/lux-toml")
    )]
    ExpectedValue(Box<toml_edit::Item>),
    #[error("expected string, but got '{0}'")]
    #[diagnostic(
        help("ensure your {TOML_FILE_NAME} matches the specification"),
        url("https://lux.lumen-labs.org/reference/lux-toml")
    )]
    ExpectedString(Box<toml_edit::Value>),
    #[error(transparent)]
    #[diagnostic(transparent)]
    GitUrlShorthandParse(#[from] git::remote::shorthand::Error),
}

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
pub enum PinError {
    #[error("package '{0}' not found in dependencies")]
    #[diagnostic(help("to add it, run 'lx add {0}'"))]
    PackageNotFound(package::Name),
    #[error("dependency '{dep}' is already {}pinned!", if *.pin_state == PinnedState::Unpinned { "un" } else { "" })]
    PinStateUnchanged {
        pin_state: PinnedState,
        dep: package::Name,
    },
    #[error("unable to parse {toml_path} for editing")]
    #[diagnostic(
        code(lux_lib::toml_edit::parse),
        help("check that the file is valid TOML and matches the expected schema"),
        url("https://lux.lumen-labs.org/reference/lux-toml")
    )]
    ParseTomlEdit {
        toml_path: String,
        source: toml_edit::TomlError,
    },
    #[error("error parsing lux.toml after edit. This is probably a bug.")]
    #[diagnostic(forward(0))]
    TomlDe(#[from] TomlDeError),
    #[error(transparent)]
    Io(#[from] tokio::io::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Fs(#[from] fs::Error),
}

/// Lux project, with methods for managing dependencies, etc.
#[derive(Clone, Debug)]
pub struct Project {
    /// The path where the `lux.toml` resides.
    lux_toml_dir: PathBuf,
    /// The project root. This is the same as [`Project::lux_toml_dir`],
    /// unless overridden by the `[project] root_dir` field.
    root: PathBuf,
    /// The parsed lux.toml.
    toml: rockspec::toml::Partial,
}

impl Project {
    /// Load a project at the specified path, if it exists
    #[tracing::instrument(level = "trace", skip_all)]
    pub fn from_exact(start: impl AsRef<Path>) -> Result<Option<Self>, Error> {
        if !start.as_ref().exists() {
            return Ok(None);
        }

        if start.as_ref().join(TOML_FILE_NAME).exists() {
            let project_toml_path = start.as_ref().join(TOML_FILE_NAME);
            let toml_content = fs::sync::read_to_string(&project_toml_path)?;
            let root = start.as_ref();

            let toml = rockspec::toml::Partial::new(
                &project_toml_path.to_string_lossy(),
                &toml_content,
                root.to_path_buf(),
            )?;
            let mut project = Project {
                lux_toml_dir: root.to_path_buf(),
                root: toml.project.root.clone(),
                toml,
            };

            if let Some(extra_rockspec) = project.extra_rockspec()? {
                project.toml = project.toml.merge(extra_rockspec);
            }

            Ok(Some(project))
        } else {
            Ok(None)
        }
    }

    /// Get the `lux.toml` path.
    pub fn toml_path(&self) -> PathBuf {
        self.lux_toml_dir.join(TOML_FILE_NAME)
    }

    /// Get the `extra.rockspec` path.
    pub fn extra_rockspec_path(&self) -> PathBuf {
        self.lux_toml_dir.join(EXTRA_ROCKSPEC_FILE_NAME)
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn toml(&self) -> &rockspec::toml::Partial {
        &self.toml
    }

    pub fn local_rockspec(&self) -> Result<rockspec::lua::Local, IntoLocalRockspecError> {
        self.toml()
            .into_local()
            .map_err(|err| IntoLocalRockspecError::TomlValidation(Box::new(err)))?
            .to_lua_rockspec()
            .map_err(|err| IntoLocalRockspecError::Rockspec(Box::new(err)))
    }

    /// Returns this project's rockspec for building it in place.
    ///
    /// The rockspec's effective source points at the project's own directory,
    /// so it can be built like any other package.
    /// Its generated rockspec uses the remote source when one can be generated.
    pub fn build_rockspec(&self) -> Result<rockspec::lua::Remote, IntoLocalRockspecError> {
        self.toml()
            .into_local()
            .map_err(|err| IntoLocalRockspecError::TomlValidation(Box::new(err)))?
            .to_build_rockspec()
            .map_err(|err| IntoLocalRockspecError::Rockspec(Box::new(err)))
    }

    pub fn remote_rockspec(
        &self,
        specrev: Option<package::version::SpecRev>,
    ) -> Result<rockspec::lua::Remote, IntoRemoteRockspecError> {
        self.toml()
            .into_remote(specrev)
            .map_err(|err| IntoRemoteRockspecError::RocksTomlValidationError(Box::new(err)))?
            .to_lua_rockspec()
            .map_err(|err| IntoRemoteRockspecError::Rockspec(Box::new(err)))
    }

    pub fn extra_rockspec(
        &self,
    ) -> Result<Option<rockspec::lua::Partial>, rockspec::lua::partial::Error> {
        if self.extra_rockspec_path().exists() {
            Ok(Some(rockspec::lua::Partial::new(
                &fs::sync::read_to_string(self.extra_rockspec_path()).map_err(io::Error::other)?,
            )?))
        } else {
            Ok(None)
        }
    }

    pub fn lua_version(&self, config: &Config) -> Result<lua::Version, rockspec::Error> {
        self.toml().lua_version_matches(config)
    }

    async fn write_toml(&mut self, project_toml: DocumentMut) -> Result<(), EditError> {
        let toml_content = project_toml.to_string();
        fs::tokio::write(self.toml_path(), &toml_content).await?;
        self.toml = rockspec::toml::Partial::new(
            self.toml_path().to_str().unwrap_or("<lux.toml>"),
            &toml_content,
            self.lux_toml_dir.clone(),
        )?;
        Ok(())
    }

    pub async fn add(
        &mut self,
        dependencies: dependency::Kind<&package::Req>,
        package_db: &PackageDB,
    ) -> Result<(), EditError> {
        let mut project_toml =
            toml_edit::DocumentMut::from_str(&fs::tokio::read_to_string(self.toml_path()).await?)?;

        prepare_dependency_tables(&mut project_toml);
        let table = match dependencies {
            dependency::Kind::Regular(_) => &mut project_toml["dependencies"],
            dependency::Kind::Build(_) => &mut project_toml["build_dependencies"],
            dependency::Kind::Test(_) => &mut project_toml["test_dependencies"],
            dependency::Kind::External(_) => &mut project_toml["external_dependencies"],
        };

        match dependencies {
            dependency::Kind::Regular(ref deps)
            | dependency::Kind::Build(ref deps)
            | dependency::Kind::Test(ref deps) => {
                for dep in deps {
                    let dep_version_str = if dep.version_req().is_any() {
                        let latest_version = package_db
                            .latest_version(dep.name())
                            .await
                            .ok_or_else(|| EditError::LatestVersionNotFound(dep.name().clone()))?;
                        latest_version
                            .to_pessimistic_version_req()
                            .unwrap_or_else(|| latest_version.to_string())
                    } else {
                        dep.version_req().to_string()
                    };
                    table[dep.name().to_string()] = toml_edit::value(dep_version_str);
                }
            }
            dependency::Kind::External(ref deps) => {
                for (name, dep) in deps {
                    if let Some(path) = &dep.header {
                        table[name]["header"] = toml_edit::value(path.to_slash_lossy().to_string());
                    }
                    if let Some(path) = &dep.library {
                        table[name]["library"] =
                            toml_edit::value(path.to_slash_lossy().to_string());
                    }
                }
            }
        };

        self.write_toml(project_toml).await?;
        Ok(())
    }

    pub async fn add_git(
        &mut self,
        dependencies: lua_dependency::Kind<&git::remote::Shorthand>,
        config: &Config,
    ) -> Result<(), EditError> {
        let mut project_toml =
            toml_edit::DocumentMut::from_str(&fs::tokio::read_to_string(self.toml_path()).await?)?;

        prepare_dependency_tables(&mut project_toml);
        let table = match dependencies {
            lua_dependency::Kind::Regular(_) => &mut project_toml["dependencies"],
            lua_dependency::Kind::Build(_) => &mut project_toml["build_dependencies"],
            lua_dependency::Kind::Test(_) => &mut project_toml["test_dependencies"],
        };

        match dependencies {
            lua_dependency::Kind::Regular(urls)
            | lua_dependency::Kind::Build(urls)
            | lua_dependency::Kind::Test(urls) => {
                for url in urls {
                    let git_url: git::remote::Url = url.clone().into();
                    let mut dep_entry = toml_edit::table();
                    match git::utils::latest_semver_tag_or_commit_sha(&git_url, config)? {
                        SemVerTagOrSha::SemVerTag(tag) => {
                            dep_entry["git"] = Item::Value(url.to_string().into());
                            dep_entry["version"] = Item::Value(tag.clone().into());
                            if tag.contains("-") {
                                // Tag contains a specrev.
                                dep_entry["rev"] = Item::Value(tag.into());
                            }
                        }
                        SemVerTagOrSha::CommitSha(sha) => {
                            dep_entry["git"] = Item::Value(url.to_string().into());
                            dep_entry["version"] = Item::Value(sha.into());
                        }
                    }
                    table[git_url.repo()] = dep_entry;
                }
            }
        }

        self.write_toml(project_toml).await?;

        Ok(())
    }

    pub async fn remove(
        &mut self,
        dependencies: dependency::Kind<&package::Name>,
    ) -> Result<(), EditError> {
        let mut project_toml =
            toml_edit::DocumentMut::from_str(&fs::tokio::read_to_string(self.toml_path()).await?)?;

        prepare_dependency_tables(&mut project_toml);
        let table = match dependencies {
            dependency::Kind::Regular(_) => &mut project_toml["dependencies"],
            dependency::Kind::Build(_) => &mut project_toml["build_dependencies"],
            dependency::Kind::Test(_) => &mut project_toml["test_dependencies"],
            dependency::Kind::External(_) => &mut project_toml["external_dependencies"],
        };

        match dependencies {
            dependency::Kind::Regular(ref deps)
            | dependency::Kind::Build(ref deps)
            | dependency::Kind::Test(ref deps) => {
                for dep in deps {
                    if table.get(dep.to_string()).is_none() {
                        return Err(EditError::PackageNotFound((*dep).clone()));
                    }
                    table[dep.to_string()] = Item::None;
                }
            }
            dependency::Kind::External(ref deps) => {
                for (name, dep) in deps {
                    if dep.header.is_some() {
                        table[name]["header"] = Item::None;
                    }
                    if dep.library.is_some() {
                        table[name]["library"] = Item::None;
                    }
                }
            }
        };

        self.write_toml(project_toml).await?;

        Ok(())
    }

    pub async fn upgrade(
        &mut self,
        dependencies: lua_dependency::Kind<&package::Name>,
        package_db: &PackageDB,
        config: &Config,
    ) -> Result<(), EditError> {
        let mut project_toml =
            toml_edit::DocumentMut::from_str(&fs::tokio::read_to_string(self.toml_path()).await?)?;

        prepare_dependency_tables(&mut project_toml);
        let table = match dependencies {
            lua_dependency::Kind::Regular(_) => &mut project_toml["dependencies"],
            lua_dependency::Kind::Build(_) => &mut project_toml["build_dependencies"],
            lua_dependency::Kind::Test(_) => &mut project_toml["test_dependencies"],
        };

        match dependencies {
            lua_dependency::Kind::Regular(deps)
            | lua_dependency::Kind::Build(deps)
            | lua_dependency::Kind::Test(deps) => {
                for dep in deps {
                    upgrade_dependency(table, dep, package_db, config).await?;
                }
            }
        }

        self.write_toml(project_toml).await?;

        Ok(())
    }

    pub async fn upgrade_all(
        &mut self,
        package_db: &PackageDB,
        config: &Config,
    ) -> Result<(), EditError> {
        if let Some(dependencies) = &self.toml().dependencies {
            let packages = dependencies
                .iter()
                .map(|dep| dep.name())
                .cloned()
                .collect_vec();
            self.upgrade(
                lua_dependency::Kind::Regular(packages.iter().collect()),
                package_db,
                config,
            )
            .await?;
        }
        if let Some(dependencies) = &self.toml().build_dependencies {
            let packages = dependencies
                .iter()
                .map(|dep| dep.name())
                .cloned()
                .collect_vec();
            self.upgrade(
                lua_dependency::Kind::Build(packages.iter().collect()),
                package_db,
                config,
            )
            .await?;
        }
        if let Some(dependencies) = &self.toml().test_dependencies {
            let packages = dependencies
                .iter()
                .map(|dep| dep.name())
                .cloned()
                .collect_vec();
            self.upgrade(
                lua_dependency::Kind::Test(packages.iter().collect()),
                package_db,
                config,
            )
            .await?;
        }
        Ok(())
    }

    async fn set_dependency_flag(
        &mut self,
        dependencies: lua_dependency::Kind<&package::Name>,
        key: &str,
        enabled: bool,
    ) -> Result<(), PinError> {
        let mut project_toml =
            toml_edit::DocumentMut::from_str(&fs::tokio::read_to_string(self.toml_path()).await?)
                .map_err(|source| PinError::ParseTomlEdit {
                toml_path: self.toml_path().to_slash_lossy().to_string(),
                source,
            })?;

        prepare_dependency_tables(&mut project_toml);
        let table = match dependencies {
            lua_dependency::Kind::Regular(_) => &mut project_toml["dependencies"],
            lua_dependency::Kind::Build(_) => &mut project_toml["build_dependencies"],
            lua_dependency::Kind::Test(_) => &mut project_toml["test_dependencies"],
        };

        match dependencies {
            lua_dependency::Kind::Regular(ref deps)
            | lua_dependency::Kind::Build(ref deps)
            | lua_dependency::Kind::Test(ref deps) => {
                for dep in deps {
                    if table.get(dep.to_string()).is_none() {
                        return Err(PinError::PackageNotFound((*dep).clone()));
                    }
                    let mut dep_item = table[dep.to_string()].clone();
                    match dep_item {
                        version @ Item::Value(_) if enabled => {
                            if let Ok(mut dep_entry) = toml_edit::table().into_table() {
                                dep_entry.set_implicit(true);
                                dep_entry["version"] = version;
                                dep_entry[key] = toml_edit::value(true);
                                table[dep.to_string()] = toml_edit::Item::Table(dep_entry);
                            }
                        }
                        Item::Table(_) => {
                            dep_item[key] = toml_edit::value(enabled);
                            table[dep.to_string()] = dep_item;
                        }
                        _ => {}
                    }
                }
            }
        }

        let toml_content = project_toml.to_string();
        fs::tokio::write(self.toml_path(), &toml_content).await?;
        self.toml = rockspec::toml::Partial::new(
            self.toml_path().to_str().unwrap_or("<lux.toml>"),
            &toml_content,
            self.lux_toml_dir.clone(),
        )?;

        Ok(())
    }

    pub async fn set_pinned_state(
        &mut self,
        dependencies: lua_dependency::Kind<&package::Name>,
        pin: PinnedState,
    ) -> Result<(), PinError> {
        self.set_dependency_flag(dependencies, "pin", pin.as_bool())
            .await
    }

    pub async fn set_opt_state(
        &mut self,
        dependencies: lua_dependency::Kind<&package::Name>,
        opt: OptState,
    ) -> Result<(), PinError> {
        self.set_dependency_flag(dependencies, "opt", opt.as_bool())
            .await
    }

    pub fn project_files(&self) -> Vec<PathBuf> {
        project_files(self.root())
    }
}

/// Get the files that Lux treats as project files
/// This respects ignore files and excludes hidden files and directories.
pub(crate) fn project_files(src: &Path) -> Vec<PathBuf> {
    ignore::WalkBuilder::new(src)
        .add(src.join(".cargo"))
        .parents(false)
        .follow_links(false)
        .build()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_type().is_some_and(|ft| ft.is_file()))
        .map(|entry| entry.into_path())
        .collect_vec()
}

/// Recursively copy the files of `src` into `dest`, honouring ignore files.
#[tracing::instrument(level = "trace")]
pub(crate) async fn copy_dir(src: &Path, dest: &Path) -> Result<(), fs::Error> {
    if src.exists() {
        for file in project_files(src) {
            let relative_src_path: PathBuf = pathdiff::diff_paths(src.join(&file), src)
                .unwrap_or_else(|| unreachable!("diff_path with self"));
            let target = dest.join(relative_src_path);
            if let Some(parent) = target.parent() {
                fs::tokio::create_dir_all(parent).await?;
            }
            fs::tokio::copy(&file, &target).await?;
            fs::make_writable(&target).await?;
        }
    }
    Ok(())
}

async fn upgraded_version_req(
    existing: Option<&str>,
    dep: &package::Name,
    package_db: &PackageDB,
) -> Result<Option<String>, EditError> {
    if let Some(existing) = existing.and_then(|existing| package::VersionReq::parse(existing).ok())
    {
        let latest = package_db
            .latest_version(dep)
            .await
            .ok_or(EditError::LatestVersionNotFound(dep.clone()))?;
        Ok(latest.upgrade_version_req(&existing))
    } else {
        Ok(None)
    }
}

async fn upgrade_dependency(
    table: &mut Item,
    dep: &package::Name,
    package_db: &PackageDB,
    config: &Config,
) -> Result<(), EditError> {
    let mut dep_item = table[dep.to_string()].clone();
    match &dep_item {
        Item::Value(val) => {
            if let Some(upgraded) = upgraded_version_req(val.as_str(), dep, package_db).await? {
                table[dep.to_string()] = toml_edit::value(upgraded);
            }
        }
        Item::Table(tbl) => {
            if let Some(git_item) = tbl.get("git") {
                let latest = resolve_git_latest(git_url_from_item(git_item)?, config)?;
                apply_git_latest(table, dep, latest);
            } else {
                if let Some(upgraded) = upgraded_version_req(
                    dep_item.get("version").and_then(Item::as_str),
                    dep,
                    package_db,
                )
                .await?
                {
                    dep_item["version"] = toml_edit::value(upgraded);
                }
                table[dep.to_string()] = dep_item;
            }
        }
        _ => {}
    }
    Ok(())
}

fn git_url_from_item(git_item: &Item) -> Result<git::remote::Shorthand, EditError> {
    let git_value = git_item
        .clone()
        .into_value()
        .map_err(|err| EditError::ExpectedValue(Box::new(err)))?;
    let git_url_str = git_value
        .as_str()
        .ok_or(EditError::ExpectedString(Box::new(git_value.clone())))?;
    Ok(git_url_str.parse()?)
}

fn resolve_git_latest(
    url: git::remote::Shorthand,
    config: &Config,
) -> Result<SemVerTagOrSha, EditError> {
    Ok(git::utils::latest_semver_tag_or_commit_sha(
        &url.into(),
        config,
    )?)
}

fn apply_git_latest(table: &mut Item, dep: &package::Name, latest: SemVerTagOrSha) {
    match latest {
        SemVerTagOrSha::SemVerTag(latest_tag) => {
            table[dep.to_string()]["version"] = Item::Value(latest_tag.clone().into());
            if latest_tag.contains("-") {
                table[dep.to_string()]["rev"] = Item::Value(latest_tag.into());
            }
        }
        SemVerTagOrSha::CommitSha(latest_sha) => {
            table[dep.to_string()]["version"] = Item::Value(latest_sha.into());
        }
    }
}

fn prepare_dependency_tables(project_toml: &mut DocumentMut) {
    if !project_toml.contains_table("dependencies") {
        if let Ok(mut table) = toml_edit::table().into_table() {
            table.set_implicit(true);
            project_toml["dependencies"] = toml_edit::Item::Table(table);
        }
    }
    if !project_toml.contains_table("build_dependencies") {
        if let Ok(mut table) = toml_edit::table().into_table() {
            table.set_implicit(true);
            project_toml["build_dependencies"] = toml_edit::Item::Table(table);
        }
    }
    if !project_toml.contains_table("test_dependencies") {
        if let Ok(mut table) = toml_edit::table().into_table() {
            table.set_implicit(true);
            project_toml["test_dependencies"] = toml_edit::Item::Table(table);
        }
    }
    if !project_toml.contains_table("external_dependencies") {
        if let Ok(mut table) = toml_edit::table().into_table() {
            table.set_implicit(true);
            project_toml["external_dependencies"] = toml_edit::Item::Table(table);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use assert_fs::prelude::{PathChild, PathCopy, PathCreateDir};
    use url::Url;

    use super::*;
    use crate::{
        config, fs,
        manifest::{metadata::Metadata, Manifest},
        package::db::PackageDB,
        rockspec::Rockspec,
    };

    #[tokio::test]
    async fn test_add_various_dependencies() {
        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/sample-projects/no-build-spec/");
        let project_root = assert_fs::TempDir::new().unwrap();
        project_root.copy_from(&sample_project, &["**"]).unwrap();
        let project_root: PathBuf = project_root.path().into();
        let mut project = Project::from_exact(&project_root).unwrap().unwrap();
        let add_dependencies =
            [package::Req::new("busted".into(), Some(">= 1.0.0".into())).unwrap()];
        let expected_dependencies =
            vec![package::Req::new("busted".into(), Some(">= 1.0.0".into()))
                .unwrap()
                .into()];

        let test_manifest_path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/test/manifest-5.1");
        let content = String::from_utf8(std::fs::read(&test_manifest_path).unwrap()).unwrap();
        let metadata = Metadata::new(&content).unwrap();
        let config = config::Builder::new().unwrap().build().unwrap();
        let package_db = PackageDB::from_manifest(
            Manifest::new(
                Url::parse("https://example.com").unwrap(),
                metadata,
                Default::default(),
            ),
            &config,
        );

        project
            .add(
                dependency::Kind::Regular(add_dependencies.iter().collect_vec()),
                &package_db,
            )
            .await
            .unwrap();

        project
            .add(
                dependency::Kind::Build(add_dependencies.iter().collect_vec()),
                &package_db,
            )
            .await
            .unwrap();
        project
            .add(
                dependency::Kind::Test(add_dependencies.iter().collect_vec()),
                &package_db,
            )
            .await
            .unwrap();

        project
            .add(
                dependency::Kind::External(HashMap::from([(
                    "lib".into(),
                    rockspec::external_dependency::Spec {
                        library: Some("path.so".into()),
                        header: None,
                    },
                )])),
                &package_db,
            )
            .await
            .unwrap();

        // Reparse the lux.toml (not usually necessary, but we want to test that the file was
        // written correctly)
        let project = Project::from_exact(&project_root).unwrap().unwrap();
        let validated_toml = project.toml().into_remote(None).unwrap();

        assert_eq!(
            validated_toml.dependencies().current_platform(),
            &expected_dependencies
        );
        assert_eq!(
            validated_toml.build_dependencies().current_platform(),
            &expected_dependencies
        );
        assert_eq!(
            validated_toml.test_dependencies().current_platform(),
            &expected_dependencies
        );
        assert_eq!(
            validated_toml
                .external_dependencies()
                .current_platform()
                .get("lib")
                .unwrap(),
            &rockspec::external_dependency::Spec {
                library: Some("path.so".into()),
                header: None
            }
        );
    }

    #[tokio::test]
    async fn test_add_unpublished_package_does_not_edit_toml() {
        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/sample-projects/no-build-spec/");
        let project_root = assert_fs::TempDir::new().unwrap();
        project_root.copy_from(&sample_project, &["**"]).unwrap();
        let project_root: PathBuf = project_root.path().into();
        let mut project = Project::from_exact(&project_root).unwrap().unwrap();
        let toml_before = fs::sync::read_to_string(project.toml_path()).unwrap();

        let test_manifest_path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/test/manifest-5.1");
        let content = String::from_utf8(std::fs::read(&test_manifest_path).unwrap()).unwrap();
        let metadata = Metadata::new(&content).unwrap();
        let config = config::Builder::new().unwrap().build().unwrap();
        let package_db = PackageDB::from_manifest(
            Manifest::new(
                Url::parse("https://example.com").unwrap(),
                metadata,
                Default::default(),
            ),
            &config,
        );

        let unknown_dependencies =
            [package::Req::from_str("not-a-package-in-any-manifest").unwrap()];
        let err = project
            .add(
                dependency::Kind::Regular(unknown_dependencies.iter().collect_vec()),
                &package_db,
            )
            .await
            .unwrap_err();

        assert!(matches!(err, EditError::LatestVersionNotFound(_)));
        assert_eq!(
            fs::sync::read_to_string(project.toml_path()).unwrap(),
            toml_before
        );
    }

    #[tokio::test]
    async fn test_upgrade_preserves_version_req_style() {
        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/sample-projects/no-build-spec/");
        let project_root = assert_fs::TempDir::new().unwrap();
        project_root.copy_from(&sample_project, &["**"]).unwrap();
        let project_root: PathBuf = project_root.path().into();
        let toml_path = project_root.join("lux.toml");

        let test_manifest_path =
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("resources/test/manifest-5.1");
        let content = String::from_utf8(std::fs::read(&test_manifest_path).unwrap()).unwrap();
        let metadata = Metadata::new(&content).unwrap();
        let config = config::Builder::default().build().unwrap();
        let package_db = PackageDB::from_manifest(
            Manifest::new(
                Url::parse("https://example.com").unwrap(),
                metadata,
                Default::default(),
            ),
            &config,
        );

        let base = r#"package = "sample-project-no-build-spec"
version = "0.1.0"
lua = ">=5.1"

[source]
url = "https://github.com/lumen-oss/luarocks-stub"

[build]
type = "builtin"
"#;
        for (input, expected) in [
            ("30log = \"~> 1.0\"", "30log = \"~> 1.3\""),
            ("30log = \"~> 1\"", "30log = \"~> 1\""),
            ("30log = \">= 1.0.0\"", "30log = \">= 1.0.0\""),
            ("30log = \"1.0.0\"", "30log = \"1.3.0\""),
        ] {
            std::fs::write(&toml_path, format!("{base}\n[dependencies]\n{input}\n")).unwrap();
            let mut project = Project::from_exact(&project_root).unwrap().unwrap();
            let packages = [package::Name::from("30log")];
            project
                .upgrade(
                    lua_dependency::Kind::Regular(packages.iter().collect()),
                    &package_db,
                    &config,
                )
                .await
                .unwrap();
            let rewritten = std::fs::read_to_string(&toml_path).unwrap();
            assert!(rewritten.contains(expected), "input {input}: {rewritten}");
        }
    }

    #[tokio::test]
    async fn test_remove_dependencies() {
        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/sample-projects/dependencies/");
        let project_root = assert_fs::TempDir::new().unwrap();
        project_root.copy_from(&sample_project, &["**"]).unwrap();
        let project_root: PathBuf = project_root.path().into();
        let mut project = Project::from_exact(&project_root).unwrap().unwrap();
        let lua_cjson = "lua-cjson".into();
        let plenary_nvim = "plenary.nvim".into();
        let remove_dependencies = vec![&lua_cjson, &plenary_nvim];
        project
            .remove(dependency::Kind::Regular(remove_dependencies.clone()))
            .await
            .unwrap();
        let check = |project: &Project| {
            for name in &remove_dependencies {
                assert!(!project
                    .toml()
                    .dependencies
                    .clone()
                    .unwrap_or_default()
                    .iter()
                    .any(|dep| &dep.name() == name));
            }
        };
        check(&project);
        // check again after reloading lux.toml
        let reloaded_project = Project::from_exact(&project_root).unwrap().unwrap();
        check(&reloaded_project);
    }

    #[tokio::test]
    async fn test_remove_nonexistent_dependency_does_not_edit_toml() {
        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/sample-projects/dependencies/");
        let project_root = assert_fs::TempDir::new().unwrap();
        project_root.copy_from(&sample_project, &["**"]).unwrap();
        let project_root: PathBuf = project_root.path().into();
        let mut project = Project::from_exact(&project_root).unwrap().unwrap();
        let toml_before = fs::sync::read_to_string(project.toml_path()).unwrap();

        let transitive_dependency = "penlight".into();
        let err = project
            .remove(dependency::Kind::Regular(vec![&transitive_dependency]))
            .await
            .unwrap_err();

        assert!(matches!(err, EditError::PackageNotFound(_)));
        assert_eq!(
            fs::sync::read_to_string(project.toml_path()).unwrap(),
            toml_before
        );
    }

    #[tokio::test]
    async fn test_extra_rockspec_parsing() {
        fn plattest_paths(build: &rockspec::build::Spec) -> &rockspec::build::backend::ModulePaths {
            let Some(rockspec::build::backend::Spec::Builtin(builtin)) = &build.backend else {
                panic!("expected builtin backend");
            };
            let module = "plattest"
                .parse::<rockspec::build::backend::Module>()
                .unwrap();
            let Some(rockspec::build::backend::ModuleSpec::ModulePaths(paths)) =
                builtin.modules.get(&module)
            else {
                panic!("expected plattest module paths");
            };
            paths
        }

        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/sample-projects/extra-rockspec/");
        let project_root = assert_fs::TempDir::new().unwrap();
        project_root.copy_from(&sample_project, &["**"]).unwrap();
        let project_root: PathBuf = project_root.path().into();
        let project = Project::from_exact(project_root).unwrap().unwrap();

        let extra_rockspec = project.extra_rockspec().unwrap();

        assert!(extra_rockspec.is_some());

        let rocks = project.toml().into_remote(None).unwrap();

        assert_eq!(rocks.package().to_string(), "custom-package");

        let build_rockspec = project.build_rockspec().unwrap();
        for build in [rocks.build(), build_rockspec.build()] {
            let unix = plattest_paths(build.get(&rockspec::platform::Identifier::Unix));
            assert_eq!(unix.sources, vec![PathBuf::from("src/plattest.c")]);
            assert_eq!(unix.libraries, vec![PathBuf::from("m")]);
            let windows = plattest_paths(build.get(&rockspec::platform::Identifier::Windows));
            assert_eq!(windows.sources, vec![PathBuf::from("src/plattest.c")]);
            assert!(windows.libraries.is_empty());
        }
    }

    #[tokio::test]
    async fn test_pin_dependencies() {
        test_pin_unpin_dependencies(PinnedState::Pinned).await
    }

    #[tokio::test]
    async fn test_unpin_dependencies() {
        test_pin_unpin_dependencies(PinnedState::Unpinned).await
    }

    async fn test_pin_unpin_dependencies(pin: PinnedState) {
        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/sample-projects/dependencies/");
        let project_root = assert_fs::TempDir::new().unwrap();
        project_root.copy_from(&sample_project, &["**"]).unwrap();
        let project_root: PathBuf = project_root.path().into();
        let mut project = Project::from_exact(&project_root).unwrap().unwrap();
        let lua_cjson = "lua-cjson".into();
        let plenary_nvim = "plenary.nvim".into();
        let pin_dependencies = vec![&lua_cjson, &plenary_nvim];
        project
            .set_pinned_state(lua_dependency::Kind::Regular(pin_dependencies.clone()), pin)
            .await
            .unwrap();
        let check = |project: &Project| {
            for name in &pin_dependencies {
                assert!(project
                    .toml()
                    .dependencies
                    .clone()
                    .unwrap_or_default()
                    .iter()
                    .any(|dep| &dep.name() == name && dep.pin == pin));
            }
        };
        check(&project);
        // check again after reloading lux.toml
        let reloaded_project = Project::from_exact(&project_root).unwrap().unwrap();
        check(&reloaded_project);
    }

    #[tokio::test]
    async fn test_set_opt_state() {
        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/sample-projects/dependencies/");
        let project_root = assert_fs::TempDir::new().unwrap();
        project_root.copy_from(&sample_project, &["**"]).unwrap();
        let project_root: PathBuf = project_root.path().into();
        let mut project = Project::from_exact(&project_root).unwrap().unwrap();
        let lua_cjson = "lua-cjson".into();
        let plenary_nvim = "plenary.nvim".into();

        project
            .set_opt_state(
                lua_dependency::Kind::Regular(vec![&lua_cjson]),
                OptState::Optional,
            )
            .await
            .unwrap();

        let check = |project: &Project, opt: OptState| {
            let dependencies = project.toml().dependencies.clone().unwrap_or_default();
            assert!(dependencies
                .iter()
                .any(|dep| dep.name() == &lua_cjson && *dep.opt() == opt));
            assert!(dependencies
                .iter()
                .any(|dep| dep.name() == &plenary_nvim && *dep.opt() == OptState::Required));
        };
        check(&project, OptState::Optional);
        let reloaded_project = Project::from_exact(&project_root).unwrap().unwrap();
        check(&reloaded_project, OptState::Optional);

        project
            .set_opt_state(
                lua_dependency::Kind::Regular(vec![&lua_cjson]),
                OptState::Required,
            )
            .await
            .unwrap();
        check(&project, OptState::Required);
        let reloaded_project = Project::from_exact(&project_root).unwrap().unwrap();
        check(&reloaded_project, OptState::Required);
    }

    #[tokio::test]
    async fn project_files_includes_cargo_directory() {
        let project_root = assert_fs::TempDir::new().unwrap();
        let cargo_dir = project_root.child(".cargo");
        cargo_dir.create_dir_all().unwrap();
        let cargo_config = cargo_dir.join("config.toml");
        fs::tokio::write(&cargo_config, "").await.unwrap();
        let project_files = project_files(&project_root);
        assert!(project_files.contains(&cargo_config.to_path_buf()));
    }

    #[tokio::test]
    async fn project_files_ignores_parent_ignore_files() {
        let tmp = assert_fs::TempDir::new().unwrap();
        let parent = tmp.child("parent");
        parent.create_dir_all().unwrap();
        fs::tokio::write(parent.join(".ignore"), "*\n")
            .await
            .unwrap();
        let src = parent.child("etc");
        src.create_dir_all().unwrap();
        let file = src.join("payload.txt");
        fs::tokio::write(&file, "hello").await.unwrap();

        let project_files = project_files(&src);
        assert!(project_files.contains(&file.to_path_buf()));
    }

    #[tokio::test]
    async fn project_root_dir_override() {
        let root_dir = assert_fs::TempDir::new().unwrap();
        let lux_toml_dir = root_dir.child("proj");
        lux_toml_dir.create_dir_all().unwrap();
        fs::tokio::write(
            lux_toml_dir.join(TOML_FILE_NAME),
            r#"
            package = "my-package"
            version = "1.0.0"
            lua = "5.1"

            [project]
            root_dir = ".."

            [build]
            type = "builtin"
            "#,
        )
        .await
        .unwrap();
        let project = Project::from_exact(lux_toml_dir.path()).unwrap().unwrap();
        assert_eq!(
            std::fs::canonicalize(project.root()).unwrap(),
            std::fs::canonicalize(root_dir.path()).unwrap()
        );
        // The `lux.toml` path must still point to the directory containing the `lux.toml`.
        assert_eq!(project.toml_path(), lux_toml_dir.join(TOML_FILE_NAME));
    }

    #[tokio::test]
    async fn from_exact_on_nonexistent_directory() {
        let empty_dir = assert_fs::TempDir::new().unwrap();
        assert!(Project::from_exact(&empty_dir).unwrap().is_none());
    }
}
