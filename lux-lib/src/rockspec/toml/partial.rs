use std::collections::HashMap;
use std::io;
use std::path::PathBuf;

use nonempty::NonEmpty;
use path_slash::PathExt;
use serde::{Deserialize, Serialize, Serializer};
use ssri::Integrity;

use crate::config::Config;
use crate::fs;
use crate::git;
use crate::hash::HasIntegrity;
use crate::lua;
use crate::operations::run;
use crate::package;
use crate::project::{self, TomlDeError, TOML_FILE_NAME};
use crate::rockspec::{self, lua_dependency, LuaVersionCompatibility, Rockspec};

use super::gen::{PackageVersionTemplate, RockSourceTemplate};
use super::lua_dependency::parse_map_to_dependency_vec_opt;
use super::Error;
use super::GenerateVersionError;

/// The `lux.toml` file for a project.
/// The only required fields are `package` and `build`, which are required to build a project using `lux build`.
/// The rest of the fields are optional, but are required to build a rockspec.
#[derive(Clone, Debug, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct Partial {
    /// The name of the rock. Lux converts it to lower case when publishing.
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"package = "my-lua-project""#))
    )]
    pub(crate) package: package::Name,
    /// The package version. If unset, Lux derives it from the current SemVer
    /// git tag (optional `v` prefix), falling back to "dev".
    ///
    /// Versions like `1.0` are corrected to `1.0.0`.
    /// Non-SemVer versions (e.g. `1.0-rc1` instead of `1.0.0-rc1`) are treated
    /// as Dev versions and cannot be compared with SemVer versions.
    #[serde(default, rename = "version")]
    #[cfg_attr(feature = "schema", schemars(with = "String"))]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"version = "1.0.0""#))
    )]
    pub(crate) version_template: PackageVersionTemplate,
    /// How to build the project. See the build backend fields below.
    ///
    /// Rocks with C sources require a C compiler. Lux does not bundle one.
    #[serde(default)]
    pub(crate) build: rockspec::build::internal::Spec,
    /// The LuaRocks rockspec format version to write to the generated rockspec
    /// ("1.0", "2.0", "3.0", "3.1", or "3.2").
    /// Defaults to "3.2" when `tl` is a build dependency, otherwise "3.1".
    ///
    /// Format 3.1 and newer expose `$(LUA_VERSION)` and
    /// `$(<BUILD_DEPENDENCY>_ROCKDIR)` to build commands and variables.
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"rockspec_format = "3.1""#))
    )]
    pub(crate) rockspec_format: Option<rockspec::Format>,
    /// How to run the project with `lx run`.
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[run]
args = ["src/main.lua"]
"#))
    )]
    pub(crate) run: Option<RunSpec>,
    /// The Lua version requirement, e.g. ">= 5.1". Required to build a rockspec.
    /// Set to "luau" to build and run the project with Luau.
    #[serde(default)]
    #[cfg_attr(feature = "schema", schemars(with = "Option<String>"))]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"lua = ">=5.1""#))
    )]
    pub(crate) lua: Option<package::VersionReq>,
    /// Metadata published to LuaRocks.
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[description]
summary = "A one-line description of the package"
detailed = """
A longer description of the package
that often spans multiple lines.
"""
license = "GPLv2"
homepage = "https://lumen-oss.github.io"
issues_url = "https://github.com/lumen-oss/lux/issues"
maintainer = "neorocks org"
labels = ["neovim", "tls", "https"]
"#))
    )]
    pub(crate) description: Option<rockspec::description::Spec>,
    /// Platforms this rock supports, mapping platform identifiers to `true` or
    /// `false` (e.g. `linux = true`).
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(with = "Option<std::collections::BTreeMap<String, bool>>")
    )]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[supported_platforms]
linux = true
windows = false
"#))
    )]
    pub(crate) supported_platforms: Option<HashMap<rockspec::platform::Identifier, bool>>,
    /// Runtime Lua dependencies, mapping package names to a version requirement
    /// (e.g. `foo = "1.0"`) or to a detailed table with `version`, `opt`, `pin`,
    /// `git`, `rev`, and `path` keys.
    ///
    /// Version requirements support the operators `==`, `~=`, `<`, `>`, `<=`,
    /// `>=`, and `~>`. `~> 2` means `>= 2, < 3`. `~= 1.5` excludes version
    /// 1.5. `!=` is an alias for `~=`. An operator is optional. Without one,
    /// the requirement is treated as `==`. Version requirements are mandatory.
    ///
    /// Dependencies are declared under `lua`, `[dependencies]`,
    /// `[build_dependencies]`, `[test_dependencies]`, and
    /// `[external_dependencies]`.
    ///
    /// Git dependencies support the `github:` (default), `gitlab:`,
    /// `codeberg:`, and `sourcehut:` shorthands, as well as full HTTPS and SSH
    /// URLs. If `rev` is unset, `version` is used as the commit SHA or tag.
    /// Lux searches the repository root for a `lux.toml` or `.rockspec` to
    /// determine the build specification, defaulting to `builtin` if none is
    /// found. Rocks with git dependencies cannot be published to LuaRocks. Git
    /// dependencies that require a custom LuaRocks build backend are not
    /// supported.
    #[serde(default, deserialize_with = "parse_map_to_dependency_vec_opt")]
    #[cfg_attr(
        feature = "schema",
        schemars(
            with = "Option<std::collections::BTreeMap<String, crate::schema::DependencyEntry>>"
        )
    )]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[dependencies]
luafilesystem = "1.0.0"

[dependencies.argparse]
version = "0.7"
opt = true

[dependencies.foo]
version = "09511782201302ade916d4b250d01a6c61b56844"
git = "github:lunarmodules/foo"

[dependencies.bar]
path = "../bar"
version = "1.0.0"
"#))
    )]
    pub(crate) dependencies: Option<Vec<lua_dependency::Spec>>,
    /// Dependencies needed at build time. Same syntax as `dependencies`.
    ///
    /// Build dependencies are installed in a separate build tree. With rockspec
    /// format 3.1 or newer, build commands and variables can access their
    /// installation directory through `$(<NAME>_ROCKDIR)`, where `<NAME>` is the
    /// dependency name in uppercase.
    ///
    /// Only build dependencies expose this variable.
    /// Unlike Luarocks, Lux does not make regular dependencies available at build time.
    #[serde(default, deserialize_with = "parse_map_to_dependency_vec_opt")]
    #[cfg_attr(
        feature = "schema",
        schemars(
            with = "Option<std::collections::BTreeMap<String, crate::schema::DependencyEntry>>"
        )
    )]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[build_dependencies]
foo = "1.0.0"

[build]
type = "cmake"

[build.variables]
FOO_INCLUDE_DIR = "$(FOO_ROCKDIR)/include"
"#))
    )]
    pub(crate) build_dependencies: Option<Vec<lua_dependency::Spec>>,
    /// System (C/FFI) dependencies, discovered via pkg-config. Each entry may
    /// set `header` and/or `library`.
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[external_dependencies.OPENSSL]
header = "openssl/ssl.h"
library = "ssl"
"#))
    )]
    pub(crate) external_dependencies: Option<HashMap<String, rockspec::external_dependency::Spec>>,
    /// Dependencies needed when running `lx test`. Same syntax as `dependencies`.
    #[serde(default, deserialize_with = "parse_map_to_dependency_vec_opt")]
    #[cfg_attr(
        feature = "schema",
        schemars(
            with = "Option<std::collections::BTreeMap<String, crate::schema::DependencyEntry>>"
        )
    )]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[test_dependencies]
busted = ">=2.0.0"
nlua = "~>0.3"
"#))
    )]
    pub(crate) test_dependencies: Option<Vec<lua_dependency::Spec>>,
    /// Templates for generating the source URL of a release.
    ///
    /// Variable substitutions:
    /// - `$(PACKAGE)`: package name
    /// - `$(VERSION)`: package version (from the git tag if not declared)
    /// - `$(REF)`: git tag or revision (priority: SemVer tag, tag, commit SHA)
    /// - `$(<VAR_NAME>)`: any environment variable
    #[serde(default, rename = "source")]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[source]
url = "https://host.com/owner/$(PACKAGE)/archive/refs/tags/$(REF).zip"
dev = "git+https://host.com/owner/$(PACKAGE).git"
"#))
    )]
    pub(crate) source_template: RockSourceTemplate,
    /// How to run the test suite with `lx test`.
    ///
    /// The `busted` backend is used when a `.busted` file exists and no backend
    /// is specified. `busted-nlua` is used when a `.busted` file exists or
    /// `busted` and `nlua` are `test_dependencies`. The `busted-nlua` backend is
    /// currently broken on macOS and Windows. Luau projects default to `tiniest`.
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[test]
type = "busted"
flags = []
"#))
    )]
    pub(crate) test: Option<rockspec::test::internal::Spec>,
    /// Additional install and deployment options.
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[deploy]
wrap_bin_scripts = false
"#))
    )]
    pub(crate) deploy: Option<rockspec::deploy::Spec>,
    /// Per-platform overrides keyed by platform identifier.
    ///
    /// Supported platform identifiers are `unix`, `linux`, `macosx`, `freebsd`,
    /// `cygwin`, `windows`, and `win32`.
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(with = "std::collections::BTreeMap<String, crate::schema::PlatformOverrides>")
    )]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[platforms.unix.dependencies]
foo = "1.0"

[platforms.unix.build.modules."foo.core"]
libraries = ["ssl"]

[platforms.unix.source]
url = "https://example.com/unix/$(PACKAGE)-$(VERSION).tar.gz"
"#))
    )]
    pub(crate) platforms: rockspec::platform::Spec,
    /// Lux-specific project settings, ignored when generating a rockspec.
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[project]
root_dir = ".."
"#))
    )]
    pub(crate) project: ProjectSpec,

    /// Used to bind the TOML to the directory containing the `lux.toml`.
    #[serde(skip, default = "PathBuf::new")]
    pub(super) lux_toml_dir: PathBuf,
}

impl HasIntegrity for Partial {
    async fn hash(&self) -> io::Result<Integrity> {
        let toml_file = self.lux_toml_dir.join(TOML_FILE_NAME);
        let content = fs::sync::read_to_string(&toml_file).map_err(io::Error::other)?;
        Ok(Integrity::from(&content))
    }
}

impl Partial {
    pub(super) fn source_templates(&self) -> rockspec::PerPlatform<RockSourceTemplate> {
        match self
            .platforms
            .resolve(&self.source_template, |overrides| overrides.source.as_ref())
        {
            Ok(templates) => templates,
            Err(err) => match err {},
        }
    }

    pub(crate) fn new(name: &str, str: &str, lux_toml_dir: PathBuf) -> Result<Self, TomlDeError> {
        let mut this = Self::new_detached(name, str, lux_toml_dir.clone())?;
        this.project.root = match this.project.root_dir {
            Some(ref root_dir) => {
                let relative_project_root = lux_toml_dir.join(root_dir);
                std::fs::canonicalize(&relative_project_root).unwrap_or(relative_project_root)
            }
            None => lux_toml_dir,
        };
        Ok(this)
    }

    pub(crate) fn new_detached(
        name: &str,
        str: &str,
        lux_toml_dir: PathBuf,
    ) -> Result<Self, TomlDeError> {
        let mut this: Self = project::parse_toml(name, str)?;
        this.lux_toml_dir = lux_toml_dir.clone();
        this.project.root = lux_toml_dir;
        Ok(this)
    }

    pub(crate) fn lux_toml_dir(&self) -> &std::path::Path {
        &self.lux_toml_dir
    }

    /// This project's Lua version requirement, if any
    pub fn lua(&self) -> Option<&package::VersionReq> {
        self.lua.as_ref()
    }

    pub fn package(&self) -> &package::Name {
        &self.package
    }

    /// Returns the current package version, which may be generated from a template
    pub fn version(&self) -> Result<package::Version, GenerateVersionError> {
        self.version_template.try_generate(&self.lux_toml_dir, None)
    }

    /// Merge the `ProjectToml` struct with an unvalidated `LuaRockspec`.
    /// The final merged struct can then be validated.
    pub fn merge(self, other: rockspec::lua::Partial) -> Self {
        Partial {
            package: other.package.unwrap_or(self.package),
            version_template: self.version_template,
            lua: other
                .dependencies
                .as_ref()
                .and_then(|deps| {
                    deps.iter()
                        .find(|dep| dep.name() == &"lua".into())
                        .and_then(|dep| {
                            if dep.version_req().is_any() {
                                None
                            } else {
                                Some(dep.version_req().clone())
                            }
                        })
                })
                .or(self.lua),
            build: other.build.unwrap_or(self.build),
            run: self.run,
            description: other.description.or(self.description),
            supported_platforms: other
                .supported_platforms
                .map(|platform_support| platform_support.platforms().clone())
                .or(self.supported_platforms),
            dependencies: other
                .dependencies
                .map(|deps| {
                    deps.into_iter()
                        .filter(|dep| dep.name() != &"lua".into())
                        .collect()
                })
                .or(self.dependencies),
            build_dependencies: other.build_dependencies.or(self.build_dependencies),
            test_dependencies: other.test_dependencies.or(self.test_dependencies),
            external_dependencies: other.external_dependencies.or(self.external_dependencies),
            source_template: self.source_template,
            test: other.test.or(self.test),
            deploy: other.deploy.or(self.deploy),
            platforms: self.platforms.merge(other.platforms),
            rockspec_format: other.format.or(self.rockspec_format),

            project: self.project,
            lux_toml_dir: self.lux_toml_dir.clone(),
        }
    }

    pub(super) fn resolve_lua_dependency_spec(
        &self,
        dep: lua_dependency::Spec,
        dependency_path_base: Option<&std::path::Path>,
    ) -> lua_dependency::Spec {
        let Some(dependency_path_base) = dependency_path_base else {
            return dep;
        };
        match &dep.source {
            Some(rockspec::source::Spec::File(path)) if path.is_dir() => dep,
            Some(rockspec::source::Spec::File(path)) => lua_dependency::Spec {
                source: Some(rockspec::source::Spec::File(
                    dependency_path_base.join(path),
                )),
                ..dep
            },
            _ => dep,
        }
    }
}

impl Partial {
    fn to_toml_value(&self) -> Result<toml::Value, String> {
        let mut table = toml::value::Table::new();
        table.insert(
            "package".to_string(),
            toml::Value::try_from(&self.package).map_err(|err| err.to_string())?,
        );
        if let Some(version) = self.version_template.explicit_version() {
            table.insert(
                "version".to_string(),
                toml::Value::String(version.to_string()),
            );
        }
        if let Some(lua) = &self.lua {
            table.insert(
                "lua".to_string(),
                toml::Value::String(lua.to_manifest_string()),
            );
        }
        if let Some(format) = &self.rockspec_format {
            table.insert(
                "rockspec_format".to_string(),
                toml::Value::String(format.to_string()),
            );
        }
        if let Some(description) = &self.description {
            if description != &rockspec::description::Spec::default() {
                table.insert(
                    "description".to_string(),
                    toml::Value::try_from(description).map_err(|err| err.to_string())?,
                );
            }
        }
        if let Some(supported_platforms) = &self.supported_platforms {
            if !supported_platforms.is_empty() {
                table.insert(
                    "supported_platforms".to_string(),
                    toml::Value::try_from(supported_platforms).map_err(|err| err.to_string())?,
                );
            }
        }
        if let Some(dependencies) = &self.dependencies {
            if !dependencies.is_empty() {
                table.insert(
                    "dependencies".to_string(),
                    toml::Value::Table(lua_dependency::dependencies_to_toml(dependencies)?),
                );
            }
        }
        if let Some(dependencies) = &self.build_dependencies {
            if !dependencies.is_empty() {
                table.insert(
                    "build_dependencies".to_string(),
                    toml::Value::Table(lua_dependency::dependencies_to_toml(dependencies)?),
                );
            }
        }
        if let Some(dependencies) = &self.external_dependencies {
            if !dependencies.is_empty() {
                table.insert(
                    "external_dependencies".to_string(),
                    toml::Value::try_from(dependencies).map_err(|err| err.to_string())?,
                );
            }
        }
        if let Some(dependencies) = &self.test_dependencies {
            if !dependencies.is_empty() {
                table.insert(
                    "test_dependencies".to_string(),
                    toml::Value::Table(lua_dependency::dependencies_to_toml(dependencies)?),
                );
            }
        }
        let source = toml::Value::try_from(&self.source_template).map_err(|err| err.to_string())?;
        if source.as_table().is_some_and(|table| !table.is_empty()) {
            table.insert("source".to_string(), source);
        }
        if let Some(test) = &self.test {
            let test = toml::Value::try_from(test).map_err(|err| err.to_string())?;
            if test.as_table().is_some_and(|table| !table.is_empty()) {
                table.insert("test".to_string(), test);
            }
        }
        if let Some(deploy) = &self.deploy {
            table.insert(
                "deploy".to_string(),
                toml::Value::try_from(deploy).map_err(|err| err.to_string())?,
            );
        }
        let build = self.build.to_toml_value()?;
        table.insert("build".to_string(), build);
        if let Some(run) = &self.run {
            table.insert(
                "run".to_string(),
                toml::Value::try_from(run).map_err(|err| err.to_string())?,
            );
        }
        let platforms = toml::Value::try_from(&self.platforms).map_err(|err| err.to_string())?;
        if platforms.as_table().is_some_and(|table| !table.is_empty()) {
            table.insert("platforms".to_string(), platforms);
        }
        if let Some(root_dir) = &self.project.root_dir {
            let mut project = toml::value::Table::new();
            project.insert(
                "root_dir".to_string(),
                toml::Value::String(root_dir.to_slash_lossy().into_owned()),
            );
            table.insert("project".to_string(), toml::Value::Table(project));
        }
        Ok(toml::Value::Table(table))
    }
}

impl TryFrom<&rockspec::lua::Remote> for Partial {
    type Error = Error;

    fn try_from(rockspec: &rockspec::lua::Remote) -> Result<Self, Self::Error> {
        let description = (rockspec.description() != &rockspec::description::Spec::default())
            .then(|| rockspec.description().clone());
        let supported_platforms = (rockspec.supported_platforms()
            != &rockspec::platform::Support::default())
            .then(|| rockspec.supported_platforms().platforms().clone());
        let dependencies = (!rockspec.dependencies().default.is_empty())
            .then(|| rockspec.dependencies().default.clone());
        let build_dependencies = (!rockspec.build_dependencies().default.is_empty())
            .then(|| rockspec.build_dependencies().default.clone());
        let external_dependencies = (!rockspec.external_dependencies().default.is_empty())
            .then(|| rockspec.external_dependencies().default.clone());
        let test_dependencies = (!rockspec.test_dependencies().default.is_empty())
            .then(|| rockspec.test_dependencies().default.clone());
        let build = rockspec::build::internal::Spec::try_from(rockspec.build().default.clone())
            .map_err(|reason| Error::UnsupportedField {
                field: "build".to_string(),
                reason,
            })?;
        let test = (!matches!(rockspec.test().default, rockspec::test::Spec::AutoDetect))
            .then(|| rockspec::test::internal::Spec::from(rockspec.test().default.clone()));
        let deploy = (rockspec.deploy().default != rockspec::deploy::Spec::default())
            .then(|| rockspec.deploy().default.clone());
        let source_template = source_template(rockspec)?;
        let platforms = platform_overrides(rockspec)?;

        Ok(Self {
            package: rockspec.package().clone(),
            version_template: PackageVersionTemplate::from_version(rockspec.version().clone()),
            build,
            rockspec_format: rockspec.format().clone(),
            run: None,
            lua: Some(rockspec.lua().clone()),
            description,
            supported_platforms,
            dependencies,
            build_dependencies,
            external_dependencies,
            test_dependencies,
            source_template,
            test,
            deploy,
            platforms,
            project: ProjectSpec::default(),
            lux_toml_dir: PathBuf::new(),
        })
    }
}

fn source_template(rockspec: &rockspec::lua::Remote) -> Result<RockSourceTemplate, Error> {
    source_template_for(rockspec, &rockspec.source().default, "source")
}

fn source_template_for(
    rockspec: &rockspec::lua::Remote,
    remote: &rockspec::source::Remote,
    field: &str,
) -> Result<RockSourceTemplate, Error> {
    let (url, tag, branch) = match &remote.source_spec {
        rockspec::source::Spec::Git(git) => {
            let (tag, branch) = match &git.git_ref {
                Some(git::Ref::Tag(tag)) => (Some(tag.clone()), None),
                Some(git::Ref::Branch(branch)) => (None, Some(branch.clone())),
                None => (None, None),
            };
            (format!("git+{}", git.url), tag, branch)
        }
        rockspec::source::Spec::Url(url) => (url.to_string(), None, None),
        rockspec::source::Spec::File(path) => {
            (format!("file://{}", path.to_slash_lossy()), None, None)
        }
        rockspec::source::Spec::Wally(_) => {
            return Err(Error::UnsupportedField {
                field: field.to_string(),
                reason: "Wally sources cannot be used as a Lux project source".to_string(),
            });
        }
    };
    let (url, dev) = match rockspec.version() {
        package::Version::SemVer(_) => (Some(url), None),
        package::Version::DevVer(_) => (None, Some(url)),
        package::Version::StringVer(_) => {
            return Err(Error::UnsupportedField {
                field: "version".to_string(),
                reason: "non-SemVer and non-dev versions cannot generate a source template"
                    .to_string(),
            });
        }
    };
    Ok(RockSourceTemplate::new(
        url,
        dev,
        remote.archive_name.clone(),
        remote.unpack_dir.clone(),
        tag,
        branch,
    ))
}

fn platform_overrides(rockspec: &rockspec::lua::Remote) -> Result<rockspec::platform::Spec, Error> {
    let mut entries: HashMap<rockspec::platform::Identifier, rockspec::platform::Overrides> =
        HashMap::new();

    for (identifier, source) in &rockspec.source().per_platform {
        let source =
            source_template_for(rockspec, source, &format!("platforms.{identifier}.source"))?;
        entries.entry(identifier.clone()).or_default().source = Some(source);
    }
    for (identifier, dependencies) in &rockspec.dependencies().per_platform {
        entries.entry(identifier.clone()).or_default().dependencies = Some(dependencies.clone());
    }
    for (identifier, dependencies) in &rockspec.build_dependencies().per_platform {
        entries
            .entry(identifier.clone())
            .or_default()
            .build_dependencies = Some(dependencies.clone());
    }
    for (identifier, dependencies) in &rockspec.external_dependencies().per_platform {
        entries
            .entry(identifier.clone())
            .or_default()
            .external_dependencies = Some(dependencies.clone());
    }
    for (identifier, dependencies) in &rockspec.test_dependencies().per_platform {
        entries
            .entry(identifier.clone())
            .or_default()
            .test_dependencies = Some(dependencies.clone());
    }
    for (identifier, build) in &rockspec.build().per_platform {
        let build = rockspec::build::internal::Spec::try_from(build.clone()).map_err(|reason| {
            Error::UnsupportedField {
                field: format!("platforms.{identifier}.build"),
                reason,
            }
        })?;
        entries.entry(identifier.clone()).or_default().build = Some(build);
    }
    for (identifier, test) in &rockspec.test().per_platform {
        entries.entry(identifier.clone()).or_default().test =
            Some(rockspec::test::internal::Spec::from(test.clone()));
    }
    for (identifier, deploy) in &rockspec.deploy().per_platform {
        entries.entry(identifier.clone()).or_default().deploy = Some(deploy.clone());
    }

    Ok(rockspec::platform::Spec { entries })
}

impl Serialize for Partial {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.to_toml_value()
            .map_err(serde::ser::Error::custom)?
            .serialize(serializer)
    }
}

impl LuaVersionCompatibility for Partial {
    fn validate_lua_version(&self, version: &lua::Version) -> Result<(), rockspec::Error> {
        if self.supports_lua_version(version) {
            Ok(())
        } else {
            Err(rockspec::Error::UnsupportedLuaVersion(
                version.clone(),
                self.package().to_owned(),
                Box::new(
                    self.version_template
                        .try_generate(&self.lux_toml_dir, None)
                        .unwrap_or(package::Version::default_dev_version()),
                ),
            ))
        }
    }

    fn validate_lua_version_from_config(&self, config: &Config) -> Result<(), rockspec::Error> {
        let _ = self.lua_version_matches(config)?;
        Ok(())
    }

    fn lua_version_matches(&self, config: &Config) -> Result<lua::Version, rockspec::Error> {
        let version = lua::Version::from(config)?.clone();
        if self.supports_lua_version(&version) {
            Ok(version)
        } else {
            Err(rockspec::Error::UnsupportedLuaVersion(
                version,
                self.package.clone(),
                Box::new(
                    self.version_template
                        .try_generate(&self.lux_toml_dir, None)
                        .unwrap_or(package::Version::default_dev_version()),
                ),
            ))
        }
    }

    fn supports_lua_version(&self, lua_version: &lua::Version) -> bool {
        self.lua.as_ref().is_none_or(|lua| {
            if lua.is_luau() {
                return matches!(lua_version, lua::Version::Luau);
            }
            lua.matches(&lua_version.as_version())
        })
    }

    fn lua_version(&self) -> Option<lua::Version> {
        if self.lua.as_ref().is_some_and(|lua| lua.is_luau()) {
            return Some(lua::Version::Luau);
        }
        for (possibility, version) in [
            ("5.5.0", lua::Version::Lua55),
            ("5.4.0", lua::Version::Lua54),
            ("5.3.0", lua::Version::Lua53),
            ("5.2.0", lua::Version::Lua52),
            ("5.1.0", lua::Version::Lua51),
        ] {
            let possibility = unsafe { possibility.parse().unwrap_unchecked() };
            if self
                .lua
                .as_ref()
                .is_none_or(|lua| lua.matches(&possibility))
            {
                return Some(version);
            }
        }
        None
    }
}

/// Lux-specific project configuration.
///
/// This is not part of the rockspec format and is ignored when generating a rockspec.
#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub(crate) struct ProjectSpec {
    /// The project root directory, relative to the directory containing the `lux.toml`.
    /// Useful for multi-project workspaces, where the build files
    /// (e.g. the cargo workspace `Cargo.toml`) do not live next to the `lux.toml`.
    root_dir: Option<PathBuf>,
    /// The project root directory, resolved from `root_dir` when deserializing.
    #[serde(skip, default)]
    pub(crate) root: PathBuf,
}

impl Default for ProjectSpec {
    fn default() -> Self {
        Self {
            root_dir: None,
            root: PathBuf::new(),
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
pub struct RunSpec {
    /// The command to execute when running the project
    pub(crate) command: Option<run::Command>,
    /// Arguments to pass to the command
    #[cfg_attr(feature = "schema", schemars(with = "Option<Vec<String>>"))]
    pub(crate) args: Option<NonEmpty<String>>,
}

impl Serialize for RunSpec {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let mut table = toml::value::Table::new();
        if let Some(command) = &self.command {
            table.insert(
                "command".to_string(),
                toml::Value::try_from(command).map_err(serde::ser::Error::custom)?,
            );
        }
        if let Some(args) = &self.args {
            table.insert(
                "args".to_string(),
                toml::Value::Array(
                    args.iter()
                        .map(|arg| toml::Value::String(arg.clone()))
                        .collect(),
                ),
            );
        }
        table.serialize(serializer)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::rockspec::{self, build, platform, test, Rockspec};

    fn convert(rockspec: &str) -> Result<String, Error> {
        rockspec::lua::Remote::new(rockspec).unwrap().to_lux_toml()
    }

    fn import_and_validate(rockspec: &str) -> (String, rockspec::toml::Local) {
        let toml = convert(rockspec).unwrap();
        let partial = Partial::new(TOML_FILE_NAME, &toml, PathBuf::new()).unwrap();
        let serialized = toml::to_string(&partial).unwrap();
        assert_eq!(
            toml::from_str::<toml::Value>(&serialized).unwrap(),
            toml::from_str::<toml::Value>(&toml).unwrap()
        );
        let local = partial.into_local().unwrap();
        (toml, local)
    }

    fn assert_build_roundtrip(rockspec: &str) {
        let (_, local) = import_and_validate(rockspec);
        let original = rockspec::lua::Remote::new(rockspec).unwrap();
        assert_eq!(
            local.build().current_platform(),
            original.build().current_platform()
        );
    }

    const SOURCE: &str = r#"source = { url = "https://example.com/foo-1.0.tar.gz" }"#;

    #[test]
    fn imports_basic_rockspec() {
        let rockspec = format!(
            r#"
rockspec_format = "3.1"
package = "say"
version = "0.1.0-1"
{SOURCE}
description = {{
    summary = "Say things",
    detailed = "A package that says things.",
    license = "MIT",
    homepage = "https://example.com/say",
    issues_url = "https://example.com/say/issues",
    maintainer = "Jane Doe",
    labels = {{ "cli", "say" }},
}}
supported_platforms = {{ "linux", "unix" }}
dependencies = {{ "lua >= 5.4", "foo >= 1.0", "bar" }}
build_dependencies = {{ "make >= 1" }}
test_dependencies = {{ "busted >= 2.0" }}
external_dependencies = {{
    OPENSSL = {{ header = "openssl/ssl.h", library = "ssl" }},
}}
build = {{
    type = "builtin",
    modules = {{
        say = "src/say.lua",
        ["say.util"] = {{ "src/a.lua", "src/b.lua" }},
        ["say.native"] = {{
            sources = {{ "src/native.c" }},
            libraries = {{ "m" }},
            defines = {{ "FOO=1", "BAR" }},
            incdirs = {{ "include" }},
            libdirs = {{ "lib" }},
        }},
    }},
    copy_directories = {{ "doc" }},
    install = {{
        lua = {{ ["say.extra"] = "src/extra.lua" }},
        conf = {{ ["config.toml"] = "config.toml" }},
        bin = {{ say = "bin/say" }},
    }},
    patches = {{ ["fix.diff"] = "--- a\n+++ b\n" }},
}}
test = {{ type = "busted", flags = {{ "--verbose" }} }}
deploy = {{ wrap_bin_scripts = false }}
"#
        );

        let (toml, local) = import_and_validate(&rockspec);
        let parsed: toml::Value = toml::from_str(&toml).unwrap();

        assert_eq!(parsed["package"].as_str(), Some("say"));
        assert_eq!(parsed["version"].as_str(), Some("0.1.0-1"));
        assert_eq!(parsed["lua"].as_str(), Some(">=5.4"));
        assert_eq!(parsed["rockspec_format"].as_str(), Some("3.1"));
        assert_eq!(
            parsed["source"]["url"].as_str(),
            Some("https://example.com/foo-1.0.tar.gz")
        );
        assert_eq!(parsed["dependencies"]["bar"].as_str(), Some("*"));
        assert_eq!(parsed["supported_platforms"]["linux"].as_bool(), Some(true));
        assert_eq!(
            parsed["build"]["modules"]["say.native"]["sources"][0].as_str(),
            Some("src/native.c")
        );
        assert_eq!(parsed["test"]["flags"][0].as_str(), Some("--verbose"));
        assert_eq!(parsed["deploy"]["wrap_bin_scripts"].as_bool(), Some(false));

        assert_eq!(local.package().to_string(), "say");
        assert_eq!(local.version().to_string(), "0.1.0-1");
        assert_eq!(local.description().summary.as_deref(), Some("Say things"));
        assert_eq!(local.description().labels, vec!["cli", "say"]);
        assert_eq!(local.dependencies().current_platform().len(), 2);
        assert_eq!(local.build_dependencies().current_platform().len(), 1);
        assert_eq!(local.test_dependencies().current_platform().len(), 1);
        assert!(local
            .external_dependencies()
            .current_platform()
            .contains_key("OPENSSL"));
        assert_eq!(
            local.build().current_platform().copy_directories,
            vec![PathBuf::from("doc")]
        );
        assert!(local
            .build()
            .current_platform()
            .patches
            .contains_key(&PathBuf::from("fix.diff")));
    }

    #[test]
    fn preserves_source_metadata() {
        let release = r#"
package = "foo"
version = "1.0-1"
source = {
    url = "git+https://github.com/example/foo",
    file = "foo-1.0.tar.gz",
    dir = "foo-1.0",
    tag = "v1.0",
}
build = { type = "builtin" }
"#;
        let (toml, _) = import_and_validate(release);
        let parsed: toml::Value = toml::from_str(&toml).unwrap();
        assert_eq!(
            parsed["source"]["url"].as_str(),
            Some("git+https://github.com/example/foo")
        );
        assert_eq!(parsed["source"]["file"].as_str(), Some("foo-1.0.tar.gz"));
        assert_eq!(parsed["source"]["dir"].as_str(), Some("foo-1.0"));
        assert_eq!(parsed["source"]["tag"].as_str(), Some("v1.0"));

        let dev = r#"
package = "foo"
version = "scm-1"
source = {
    url = "git+https://github.com/example/foo",
    branch = "main",
}
build = { type = "builtin" }
"#;
        let (toml, _) = import_and_validate(dev);
        let parsed: toml::Value = toml::from_str(&toml).unwrap();
        assert_eq!(
            parsed["source"]["dev"].as_str(),
            Some("git+https://github.com/example/foo")
        );
        assert_eq!(parsed["source"]["branch"].as_str(), Some("main"));
    }

    #[test]
    fn imports_supported_build_backends() {
        let cases = [
            format!(
                r#"
package = "foo"
version = "1.0-1"
{SOURCE}
build = {{
    type = "make",
    makefile = "GNUmakefile",
    build_target = "all",
    build_pass = false,
    install_target = "dest",
    install_pass = false,
    build_variables = {{ CFLAGS = "-O2" }},
    install_variables = {{ PREFIX = "x" }},
    variables = {{ V = "1" }},
}}
"#
            ),
            format!(
                r#"
package = "foo"
version = "1.0-1"
{SOURCE}
build = {{
    type = "cmake",
    cmake = "cmake_minimum_required(VERSION 3.10)",
    build_pass = false,
    install_pass = false,
    variables = {{ FOO = "bar" }},
}}
"#
            ),
            format!(
                r#"
package = "foo"
version = "1.0-1"
{SOURCE}
build = {{
    type = "command",
    build_command = "make",
    install_command = "make install",
}}
"#
            ),
            format!(
                r#"
package = "foo"
version = "1.0-1"
{SOURCE}
build = {{
    type = "rust-mlua",
    modules = {{ "foo", bar = "baz" }},
    target_path = "path/to/target",
    default_features = false,
    include = {{ "file.lua", ["path/to/other.lua"] = "other.lua" }},
    features = {{ "extra", "features" }},
    cargo_extra_args = {{ "--locked" }},
}}
"#
            ),
            format!(
                r#"
package = "foo"
version = "1.0-1"
{SOURCE}
build = {{
    type = "rust-binary",
    package = "foo-cli",
    features = {{ "extra", "features" }},
}}
"#
            ),
            format!(
                r#"
package = "foo"
version = "1.0-1"
{SOURCE}
build = {{
    type = "treesitter-parser",
    lang = "haskell",
    parser = false,
    generate = true,
    location = "libs/tree-sitter-haskell",
    queries = {{ ["highlights.scm"] = "(signature) @function" }},
}}
"#
            ),
            format!(
                r#"
package = "foo"
version = "1.0-1"
{SOURCE}
build = {{ type = "source" }}
"#
            ),
            format!(
                r#"
package = "foo"
version = "1.0-1"
{SOURCE}
build = {{ type = "none" }}
"#
            ),
            format!(
                r#"
package = "foo"
version = "1.0-1"
{SOURCE}
build = {{ type = "luarocks-build-custom" }}
"#
            ),
        ];

        for rockspec in cases {
            assert_build_roundtrip(&rockspec);
        }
    }

    #[test]
    fn preserves_platform_overrides() {
        let rockspec = format!(
            r#"
package = "foo"
version = "1.0-1"
{SOURCE}
dependencies = {{
    "base-dep 1.0",
    platforms = {{
        linux = {{ "linux-dep 1.0" }},
        windows = {{ "win-dep 1.0" }},
    }},
}}
build_dependencies = {{
    "base-build 1.0",
    platforms = {{
        linux = {{ "linux-build 1.0" }},
    }},
}}
test_dependencies = {{
    "base-test 1.0",
    platforms = {{
        linux = {{ "linux-test 1.0" }},
    }},
}}
external_dependencies = {{
    FOO = {{ header = "foo.h" }},
    platforms = {{
        linux = {{ BAR = {{ library = "bar.so" }} }},
    }},
}}
build = {{
    type = "builtin",
    modules = {{ base = "base.lua" }},
    platforms = {{
        linux = {{ modules = {{ native = "native.c" }} }},
        windows = {{ modules = {{ win = "win.c" }} }},
    }},
}}
test = {{
    type = "busted",
    flags = {{ "--base" }},
    platforms = {{
        linux = {{ flags = {{ "--linux" }} }},
    }},
}}
deploy = {{
    wrap_bin_scripts = true,
    platforms = {{
        linux = {{ wrap_bin_scripts = false }},
    }},
}}
"#
        );

        let (toml, local) = import_and_validate(&rockspec);
        let parsed: toml::Value = toml::from_str(&toml).unwrap();
        assert_eq!(
            parsed["platforms"]["linux"]["dependencies"]["base-dep"].as_str(),
            Some("==1.0")
        );
        assert_eq!(
            parsed["platforms"]["linux"]["dependencies"]["linux-dep"].as_str(),
            Some("==1.0")
        );
        assert!(parsed["platforms"]["linux"]["build"]["modules"]
            .get("native")
            .is_some());

        let dependency_names = |deps: &Vec<lua_dependency::Spec>| {
            deps.iter()
                .map(|dep| dep.name().to_string())
                .collect::<Vec<_>>()
        };
        let linux = local.dependencies().get(&platform::Identifier::Linux);
        let linux_names = dependency_names(linux);
        assert!(linux_names.contains(&"base-dep".to_string()));
        assert!(linux_names.contains(&"linux-dep".to_string()));
        assert!(!linux_names.contains(&"win-dep".to_string()));
        let windows = local.dependencies().get(&platform::Identifier::Windows);
        let windows_names = dependency_names(windows);
        assert!(windows_names.contains(&"base-dep".to_string()));
        assert!(windows_names.contains(&"win-dep".to_string()));
        assert!(!windows_names.contains(&"linux-dep".to_string()));

        let build_dependencies =
            dependency_names(local.build_dependencies().get(&platform::Identifier::Linux));
        assert!(build_dependencies.contains(&"base-build".to_string()));
        assert!(build_dependencies.contains(&"linux-build".to_string()));

        let test_dependencies =
            dependency_names(local.test_dependencies().get(&platform::Identifier::Linux));
        assert!(test_dependencies.contains(&"base-test".to_string()));
        assert!(test_dependencies.contains(&"linux-test".to_string()));

        assert!(local
            .external_dependencies()
            .get(&platform::Identifier::Linux)
            .contains_key("BAR"));
        assert!(!local
            .external_dependencies()
            .get(&platform::Identifier::Windows)
            .contains_key("BAR"));

        let linux_build = local.build().get(&platform::Identifier::Linux);
        let Some(build::backend::Spec::Builtin(builtin)) = &linux_build.backend else {
            panic!("expected builtin backend");
        };
        let base_module: build::backend::Module = "base".parse().unwrap();
        let native_module: build::backend::Module = "native".parse().unwrap();
        assert!(builtin.modules.contains_key(&base_module));
        assert!(builtin.modules.contains_key(&native_module));

        let windows_build = local.build().get(&platform::Identifier::Windows);
        let Some(build::backend::Spec::Builtin(builtin)) = &windows_build.backend else {
            panic!("expected builtin backend");
        };
        assert!(builtin.modules.contains_key(&base_module));
        let win_module: build::backend::Module = "win".parse().unwrap();
        assert!(builtin.modules.contains_key(&win_module));
        assert!(!builtin.modules.contains_key(&native_module));

        let test::Spec::Busted(linux_test) = local.test().get(&platform::Identifier::Linux) else {
            panic!("expected busted test spec");
        };
        assert!(linux_test.flags().contains(&"--linux".to_string()));
        assert!(
            !local
                .deploy()
                .get(&platform::Identifier::Linux)
                .wrap_bin_scripts
        );
        assert!(
            local
                .deploy()
                .get(&platform::Identifier::Windows)
                .wrap_bin_scripts
        );

        let generated = Partial::new(TOML_FILE_NAME, &toml, PathBuf::new())
            .unwrap()
            .into_remote(None)
            .unwrap()
            .to_lua_remote_rockspec_string()
            .unwrap();
        let reparsed = rockspec::lua::Remote::new(&generated).unwrap();
        assert!(
            dependency_names(reparsed.dependencies().get(&platform::Identifier::Linux),)
                .contains(&"linux-dep".to_string())
        );
        assert!(
            dependency_names(reparsed.dependencies().get(&platform::Identifier::Windows),)
                .contains(&"win-dep".to_string())
        );
    }

    #[test]
    fn preserves_source_platform_overrides() {
        let rockspec = r#"
package = "foo"
version = "1.0-1"
source = {
    url = "https://example.com/foo-1.0.tar.gz",
    file = "foo-1.0.tar.gz",
    dir = "foo-1.0",
    platforms = {
        linux = {
            url = "https://example.com/foo-1.0-linux.tar.gz",
            file = "foo-linux.tar.gz",
        },
        windows = {
            url = "git+https://example.com/foo.git",
            branch = "windows",
        },
    },
}
build = { type = "builtin" }
"#;
        let (toml, _) = import_and_validate(rockspec);
        let parsed: toml::Value = toml::from_str(&toml).unwrap();
        assert_eq!(
            parsed["platforms"]["linux"]["source"]["url"].as_str(),
            Some("https://example.com/foo-1.0-linux.tar.gz")
        );
        assert_eq!(
            parsed["platforms"]["linux"]["source"]["file"].as_str(),
            Some("foo-linux.tar.gz")
        );
        assert_eq!(
            parsed["platforms"]["windows"]["source"]["url"].as_str(),
            Some("git+https://example.com/foo.git")
        );
        assert_eq!(
            parsed["platforms"]["windows"]["source"]["branch"].as_str(),
            Some("windows")
        );

        let generated = Partial::new(TOML_FILE_NAME, &toml, PathBuf::new())
            .unwrap()
            .into_remote(None)
            .unwrap()
            .to_lua_remote_rockspec_string()
            .unwrap();
        let reparsed = rockspec::lua::Remote::new(&generated).unwrap();

        let linux = reparsed.source().get(&platform::Identifier::Linux);
        assert_eq!(
            linux.unpack_dir.as_deref(),
            Some(std::path::Path::new("foo-1.0"))
        );
        assert!(matches!(
            &linux.source_spec,
            rockspec::source::Spec::Url(url)
                if url.as_str() == "https://example.com/foo-1.0-linux.tar.gz"
        ));

        let windows = reparsed.source().get(&platform::Identifier::Windows);
        let rockspec::source::Spec::Git(git) = &windows.source_spec else {
            panic!("expected git source for Windows");
        };
        assert_eq!(git.url.to_string(), "https://example.com/foo.git");
        assert_eq!(git.git_ref, Some(git::Ref::Branch("windows".into())));
    }

    #[test]
    fn infers_module_keys_from_lists() {
        let rockspec = format!(
            r#"
package = "foo"
version = "1.0-1"
{SOURCE}
build = {{
    type = "builtin",
    modules = {{ "path/to/foo.lua", "pkg/init.lua" }},
    install = {{ lib = {{ "libfoo.so" }} }},
}}
"#
        );
        let (toml, local) = import_and_validate(&rockspec);
        let parsed: toml::Value = toml::from_str(&toml).unwrap();
        assert_eq!(
            parsed["build"]["modules"]["path.to.foo"].as_str(),
            Some("path/to/foo.lua")
        );
        assert_eq!(
            parsed["build"]["modules"]["pkg.init"].as_str(),
            Some("pkg/init.lua")
        );
        assert_eq!(
            parsed["build"]["install"]["lib"]["libfoo"].as_str(),
            Some("libfoo.so")
        );
        let Some(build::backend::Spec::Builtin(builtin)) =
            &local.build().current_platform().backend
        else {
            panic!("expected builtin backend");
        };
        let path_to_foo: build::backend::Module = "path.to.foo".parse().unwrap();
        let pkg_init: build::backend::Module = "pkg.init".parse().unwrap();
        assert!(builtin.modules.contains_key(&path_to_foo));
        assert!(builtin.modules.contains_key(&pkg_init));
    }

    #[test]
    fn infers_include_keys_from_lists() {
        let manifest = r#"
package = "foo"
lua = ">=5.1"

[build]
type = "rust-mlua"
include = ["file.lua", "path/to/other.lua"]

[build.modules]
foo = "foo"
"#;
        let partial = Partial::new(TOML_FILE_NAME, manifest, PathBuf::new()).unwrap();
        let serialized = toml::to_string(&partial).unwrap();
        let parsed: toml::Value = toml::from_str(&serialized).unwrap();
        assert_eq!(
            parsed["build"]["include"]["file.lua"].as_str(),
            Some("file.lua")
        );
        assert_eq!(
            parsed["build"]["include"]["path/to/other.lua"].as_str(),
            Some("path/to/other.lua")
        );
    }

    #[test]
    fn rejects_duplicate_dependencies() {
        let rockspec = format!(
            r#"
package = "foo"
version = "1.0-1"
{SOURCE}
dependencies = {{ "foo 1.0", "foo >= 2.0" }}
build = {{ type = "builtin" }}
"#
        );
        let error = convert(&rockspec).unwrap_err();
        assert!(matches!(error, Error::Serialize(reason) if reason.contains("duplicate")));
    }

    #[test]
    fn imports_test_backends() {
        let cases = [
            (
                r#"test = { type = "busted-nlua", flags = { "--no-lua" } }"#,
                "busted-nlua",
            ),
            (r#"test = { type = "tiniest" }"#, "tiniest"),
            (
                r#"test = { type = "command", command = "make", flags = { "test" } }"#,
                "command",
            ),
            (
                r#"test = { type = "command", script = "tests.lua", flags = { "fast" } }"#,
                "command",
            ),
        ];

        for (test_spec, expected_type) in cases {
            let rockspec = format!(
                r#"
package = "foo"
version = "1.0-1"
{SOURCE}
build = {{ type = "builtin" }}
{test_spec}
"#
            );
            let (toml, _) = import_and_validate(&rockspec);
            let parsed: toml::Value = toml::from_str(&toml).unwrap();
            assert_eq!(parsed["test"]["type"].as_str(), Some(expected_type));
        }
    }

    #[test]
    fn output_is_deterministic() {
        let rockspec = format!(
            r#"
package = "foo"
version = "1.0-1"
{SOURCE}
dependencies = {{ "zeta 1.0", "alpha >= 2.0" }}
build = {{
    type = "make",
    variables = {{ Z = "1", A = "2" }},
}}
"#
        );
        assert_eq!(convert(&rockspec).unwrap(), convert(&rockspec).unwrap());
    }

    #[test]
    fn serialized_run_spec_roundtrips() {
        let value: toml::Value = toml::from_str(
            r#"
command = "make"
args = ["test", "--verbose"]
"#,
        )
        .unwrap();
        let run: RunSpec = value.clone().try_into().unwrap();
        assert_eq!(toml::Value::try_from(&run).unwrap(), value);
        let restored: RunSpec = toml::Value::try_from(&run).unwrap().try_into().unwrap();
        assert_eq!(restored.command.unwrap().to_string(), "make");
        assert_eq!(
            restored.args.unwrap().into_iter().collect::<Vec<_>>(),
            vec!["test".to_string(), "--verbose".to_string()]
        );
    }
}
