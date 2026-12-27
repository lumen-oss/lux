//! Conversion from the Lua-facing build spec to the public one.

use serde::{Serialize, Serializer};

use super::super::platform;
use super::super::platform::PartialOverride;

use super::backend::builtin::internal::{
    AmbiguousOverrideError, ModulePathsMissingSources, ModuleSpec,
};
use super::backend::ParseLuaModuleError;
use super::*;

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
pub enum Error {
    #[error("'builtin' modules should not have list elements")]
    ModulesHaveListElements,
    #[error("no 'modules' specified for the 'rust-mlua' build backend")]
    NoModulesSpecified,
    #[error("no 'lang' specified for 'treesitter-parser' build backend")]
    NoTreesitterParserLanguageSpecified,
    #[error("invalid 'rust-mlua' modules format")]
    InvalidRustMLuaFormat,
    #[error(transparent)]
    #[diagnostic(transparent)]
    ModulePathsMissingSources(#[from] ModulePathsMissingSources),
    #[error(transparent)]
    #[diagnostic(transparent)]
    ParseLuaModuleError(#[from] ParseLuaModuleError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    AmbiguousOverride(#[from] AmbiguousOverrideError),
}

#[derive(Debug, PartialEq, Deserialize, Default, Clone, lux_macros::AsLuaKV)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[display_lua(key = "build")]
pub(crate) struct Spec {
    /// The build backend to use: "builtin", "make", "cmake",
    /// "command", "none", "rust-mlua", "rust-binary", or "treesitter-parser".
    /// Any other value is treated as a custom LuaRocks build backend.
    /// Default: "builtin".
    ///
    /// `make` requires Make, `cmake` requires CMake, and `rust-mlua`/`rust-binary`
    /// require a Rust toolchain. Set `type = "none"` to copy source files
    /// without building.
    ///
    /// For Luau projects, `builtin` auto-detects `.luau` modules. Native
    /// dependencies are not supported. Luau modules are transpiled to Lua when
    /// the project targets a Lua runtime.
    ///
    /// For Teal projects, `builtin` installs `.tl` and `.d.tl` sources next to
    /// Lua modules and compiles `.tl` modules when `tl` is a build dependency.
    #[serde(rename = "type", default)]
    #[display_lua(rename = "type")]
    #[cfg_attr(feature = "schema", schemars(with = "Option<String>"))]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[build]
type = "builtin"
"#))
    )]
    pub(crate) build_type: Option<Type>,
    /// Modules to build, mapping module names (as used by `require`) to a source
    /// path, a list of C sources, or a table with `sources`, `libraries`,
    /// `defines`, `incdirs`, and `libdirs`.
    #[serde(
        rename = "modules",
        default,
        deserialize_with = "deserialize_map_or_seq"
    )]
    #[display_lua(rename = "modules", convert_with = "display_builtin_spec")]
    #[cfg_attr(
        feature = "schema",
        schemars(with = "Option<std::collections::BTreeMap<String, crate::schema::ModuleSpec>>")
    )]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[build.modules]
"foo.main" = "lua/foo.lua"
"foo.bla" = ["src/bla.c"]

[build.modules."foo.core"]
sources = ["src/core.c", "src/extra.c"]
libraries = ["ssl"]
defines = ["FOO=bar", "USE_BLA"]
incdirs = []
libdirs = []
"#))
    )]
    pub(crate) builtin_spec: Option<HashMap<serde_util::LuaTableKey, ModuleSpec>>,
    /// Makefile to use. Default: "Makefile" ("Makefile.win" on Windows).
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[build]
type = "make"
makefile = "Makefile"
build_target = ""
build_pass = true
install_target = "install"
install_pass = true
build_variables = {}
install_variables = {}
variables = {}
"#))
    )]
    pub(crate) makefile: Option<PathBuf>,
    /// Target passed to `make` during the build pass. Default: empty.
    #[serde(rename = "build_target", default)]
    #[display_lua(rename = "build_target")]
    pub(crate) make_build_target: Option<String>,
    /// Whether to perform a build pass. Default: `true`.
    #[serde(default)]
    pub(crate) build_pass: Option<bool>,
    /// Target passed to `make` during the install pass. Default: "install".
    #[serde(rename = "install_target", default)]
    #[display_lua(rename = "install_target")]
    pub(crate) make_install_target: Option<String>,
    /// Whether to perform an install pass. Default: `true`.
    #[serde(default)]
    pub(crate) install_pass: Option<bool>,
    /// Make variable assignments for the build pass.
    ///
    /// Supports the same variable substitutions as `variables`.
    #[serde(rename = "build_variables", default)]
    #[display_lua(rename = "build_variables")]
    pub(crate) make_build_variables: Option<HashMap<String, String>>,
    /// Make variable assignments for the install pass.
    ///
    /// Supports the same variable substitutions as `variables`.
    #[serde(rename = "install_variables", default)]
    #[display_lua(rename = "install_variables")]
    pub(crate) make_install_variables: Option<HashMap<String, String>>,
    /// Make or CMake variable assignments applied to both passes.
    ///
    /// Values support variable substitutions:
    /// - `$(LUA_VERSION)`: target Lua version
    /// - `$(<NAME>_ROCKDIR)`: install directory of a build dependency
    /// - `$(PREFIX)`, `$(LIBDIR)`, `$(LUADIR)`, `$(BINDIR)`, `$(CONFDIR)`, `$(DOCDIR)`
    /// - `$(LUA)`, `$(LUA_INCDIR)`, `$(LUA_LIBDIR)`, `$(LUA_BINDIR)`, `$(LUALIB)`
    /// - `$(<EXTERNAL_DEP>_INCDIR)`, `$(<EXTERNAL_DEP>_LIBDIR)`, `$(<EXTERNAL_DEP>_BINDIR)`
    /// - environment variables
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[build]
type = "cmake"

[build.variables]
FOO_INCLUDE_DIR = "$(FOO_ROCKDIR)/include"
LUA_VERSION = "$(LUA_VERSION)"
"#))
    )]
    pub(crate) variables: Option<HashMap<String, String>>,
    /// Contents of the generated "CMakeLists.txt". If unset, the project's own
    /// file is used.
    ///
    /// Environment variables: `CMAKE_MODULE_PATH`, `CMAKE_INCLUDE_PATH`,
    /// `CMAKE_LIBRARY_PATH`.
    #[serde(rename = "cmake", default)]
    #[display_lua(rename = "cmake")]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[build]
type = "cmake"
cmake = """
<content>
"""
"#))
    )]
    pub(crate) cmake_lists_content: Option<String>,
    /// Command to run to build the package.
    ///
    /// Supports the same variable substitutions as `build.variables`.
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[build]
type = "command"
build_command = "make"
install_command = "make install"
"#))
    )]
    pub(crate) build_command: Option<String>,
    /// Command to run to install the package.
    ///
    /// Supports the same variable substitutions as `build.variables`.
    #[serde(default)]
    pub(crate) install_command: Option<String>,
    /// Files to install, by category ("lua", "lib", "conf", "bin").
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[build.install.lua]
"foo.bar" = "src/bar.lua"

[build.install.lib]
"foo.bar" = "lib/bar.so"

[build.install.conf]

[build.install.bin]
"#))
    )]
    pub(crate) install: Option<super::Install>,
    /// Directories in the source tree to copy as-is into the rock's "etc" tree.
    /// Do not use "lua", "lib", "rock_manifest", or the rockspec file name.
    #[serde(default, deserialize_with = "deserialize_copy_directories")]
    #[cfg_attr(feature = "schema", schemars(with = "Option<Vec<String>>"))]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[build]
copy_directories = ["plugin", "ftplugin"]
"#))
    )]
    pub(crate) copy_directories: Option<Vec<PathBuf>>,
    /// Patches to apply before building, mapping file names to patch contents.
    /// Lux accepts any format supported by the [`diffy`](https://docs.rs/diffy/latest/diffy/) crate.
    /// LuaRocks only supports unified diff.
    #[serde(default)]
    #[display_lua(convert_with = "display_path_string_map")]
    #[cfg_attr(
        feature = "schema",
        schemars(with = "Option<std::collections::BTreeMap<String, String>>")
    )]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[build.patches]
"lua51-support.diff" = """
--- old/mymodule.c....
"""
"#))
    )]
    pub(crate) patches: Option<HashMap<PathBuf, String>>,
    /// The cargo target directory, if it is not `<source>/target`.
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[build]
type = "rust-mlua"
target_path = "target"
default_features = false
features = []
cargo_extra_args = []

[build.modules]
"foo.main" = "alt_name"

[build.include]
"relative/path/to/file.lua" = "target-file.lua"
"#))
    )]
    pub(crate) target_path: Option<PathBuf>,
    /// Whether to build a cargo package with default features. Default: `true`.
    #[serde(default)]
    pub(crate) default_features: Option<bool>,
    /// Cargo features to enable.
    #[serde(default)]
    pub(crate) features: Option<Vec<String>>,
    /// Additional arguments to pass to cargo.
    pub(crate) cargo_extra_args: Option<Vec<String>>,
    /// The cargo package to build.
    /// Required for "rust-binary" in multi-package workspaces.
    #[serde(default)]
    pub(crate) package: Option<String>,
    /// Additional files to copy into the rock's "lua" directory, mapping source
    /// paths to destinations.
    #[serde(default, deserialize_with = "deserialize_map_or_seq")]
    #[display_lua(convert_with = "display_include")]
    #[cfg_attr(
        feature = "schema",
        schemars(with = "Option<std::collections::BTreeMap<String, String>>")
    )]
    pub(crate) include: Option<HashMap<serde_util::LuaTableKey, PathBuf>>,
    /// The parser language, e.g. "haskell". Required for "treesitter-parser".
    #[serde(default)]
    #[cfg_attr(
        feature = "schema",
        schemars(extend("x-lux-toml-example" = r#"
[build]
type = "treesitter-parser"
lang = "haskell"
parser = true
generate = true
location = "libs/tree-sitter-haskell"

[build.queries."highlights.scm"] = """
(signature
  name: (variable) @function)
"""
"#))
    )]
    pub(crate) lang: Option<String>,
    /// Whether to build the tree-sitter parser. Set to `false` for query-only packages.
    /// Default: `false`.
    #[serde(default)]
    pub(crate) parser: Option<bool>,
    /// Whether to generate the tree-sitter parser sources before building.
    /// Default: `false`.
    #[serde(default)]
    pub(crate) generate: Option<bool>,
    /// Location of the tree-sitter grammar, relative to the source root.
    #[serde(default)]
    pub(crate) location: Option<PathBuf>,
    /// Embedded queries to install into "etc/queries", mapping file names to
    /// contents.
    #[serde(default)]
    #[display_lua(convert_with = "display_path_string_map")]
    #[cfg_attr(
        feature = "schema",
        schemars(with = "Option<std::collections::BTreeMap<String, String>>")
    )]
    pub(crate) queries: Option<HashMap<PathBuf, String>>,
}

impl Spec {
    fn path_value(path: &PathBuf) -> toml::Value {
        toml::Value::String(path.to_slash_lossy().into_owned())
    }

    fn string_map_value(map: &HashMap<String, String>) -> toml::Value {
        let mut table = toml::value::Table::new();
        for (key, value) in map {
            table.insert(key.clone(), toml::Value::String(value.clone()));
        }
        toml::Value::Table(table)
    }

    pub(crate) fn to_toml_value(&self) -> Result<toml::Value, String> {
        let mut table = toml::value::Table::new();
        if let Some(build_type) = &self.build_type {
            table.insert(
                "type".to_string(),
                toml::Value::String(build_type.to_string()),
            );
        }
        if let Some(modules) = &self.builtin_spec {
            let mut module_table = toml::value::Table::new();
            for (key, spec) in modules {
                let key = match key {
                    serde_util::LuaTableKey::StringKey(key) => key.clone(),
                    serde_util::LuaTableKey::IntKey(_) => match spec.infer_module() {
                        Ok(Some(module)) => module.as_str().to_string(),
                        Ok(None) => {
                            return Err(
                                "module lists cannot be represented in a Lux manifest".to_string()
                            );
                        }
                        Err(err) => return Err(err.to_string()),
                    },
                };
                if module_table
                    .insert(key.clone(), spec.to_toml_value())
                    .is_some()
                {
                    return Err(format!("duplicate module '{key}' in build.modules"));
                }
            }
            table.insert("modules".to_string(), toml::Value::Table(module_table));
        }
        if let Some(makefile) = &self.makefile {
            table.insert("makefile".to_string(), Self::path_value(makefile));
        }
        if let Some(value) = &self.make_build_target {
            table.insert(
                "build_target".to_string(),
                toml::Value::String(value.clone()),
            );
        }
        if let Some(value) = self.build_pass {
            table.insert("build_pass".to_string(), toml::Value::Boolean(value));
        }
        if let Some(value) = &self.make_install_target {
            table.insert(
                "install_target".to_string(),
                toml::Value::String(value.clone()),
            );
        }
        if let Some(value) = self.install_pass {
            table.insert("install_pass".to_string(), toml::Value::Boolean(value));
        }
        if let Some(map) = &self.make_build_variables {
            table.insert("build_variables".to_string(), Self::string_map_value(map));
        }
        if let Some(map) = &self.make_install_variables {
            table.insert("install_variables".to_string(), Self::string_map_value(map));
        }
        if let Some(map) = &self.variables {
            table.insert("variables".to_string(), Self::string_map_value(map));
        }
        if let Some(content) = &self.cmake_lists_content {
            table.insert("cmake".to_string(), toml::Value::String(content.clone()));
        }
        if let Some(command) = &self.build_command {
            table.insert(
                "build_command".to_string(),
                toml::Value::String(command.clone()),
            );
        }
        if let Some(command) = &self.install_command {
            table.insert(
                "install_command".to_string(),
                toml::Value::String(command.clone()),
            );
        }
        if let Some(install) = &self.install {
            let install = install.to_toml_table()?;
            if !install.is_empty() {
                table.insert("install".to_string(), toml::Value::Table(install));
            }
        }
        if let Some(directories) = &self.copy_directories {
            if !directories.is_empty() {
                table.insert(
                    "copy_directories".to_string(),
                    toml::Value::Array(directories.iter().map(Self::path_value).collect()),
                );
            }
        }
        if let Some(patches) = &self.patches {
            if !patches.is_empty() {
                let mut patch_table = toml::value::Table::new();
                for (path, content) in patches {
                    patch_table.insert(
                        path.to_slash_lossy().into_owned(),
                        toml::Value::String(content.clone()),
                    );
                }
                table.insert("patches".to_string(), toml::Value::Table(patch_table));
            }
        }
        if let Some(value) = &self.target_path {
            table.insert("target_path".to_string(), Self::path_value(value));
        }
        if let Some(value) = self.default_features {
            table.insert("default_features".to_string(), toml::Value::Boolean(value));
        }
        if let Some(features) = &self.features {
            if !features.is_empty() {
                table.insert(
                    "features".to_string(),
                    toml::Value::Array(
                        features
                            .iter()
                            .map(|feature| toml::Value::String(feature.clone()))
                            .collect(),
                    ),
                );
            }
        }
        if let Some(args) = &self.cargo_extra_args {
            if !args.is_empty() {
                table.insert(
                    "cargo_extra_args".to_string(),
                    toml::Value::Array(
                        args.iter()
                            .map(|arg| toml::Value::String(arg.clone()))
                            .collect(),
                    ),
                );
            }
        }
        if let Some(package) = &self.package {
            table.insert("package".to_string(), toml::Value::String(package.clone()));
        }
        if let Some(include) = &self.include {
            if !include.is_empty() {
                let mut include_table = toml::value::Table::new();
                for (key, value) in include {
                    let key = match key {
                        serde_util::LuaTableKey::StringKey(key) => key.clone(),
                        serde_util::LuaTableKey::IntKey(_) => value.to_slash_lossy().into_owned(),
                    };
                    if include_table
                        .insert(key.clone(), Self::path_value(value))
                        .is_some()
                    {
                        return Err(format!("duplicate include path '{key}' in build.include"));
                    }
                }
                table.insert("include".to_string(), toml::Value::Table(include_table));
            }
        }
        if let Some(lang) = &self.lang {
            table.insert("lang".to_string(), toml::Value::String(lang.clone()));
        }
        if let Some(parser) = self.parser {
            table.insert("parser".to_string(), toml::Value::Boolean(parser));
        }
        if let Some(generate) = self.generate {
            table.insert("generate".to_string(), toml::Value::Boolean(generate));
        }
        if let Some(location) = &self.location {
            table.insert("location".to_string(), Self::path_value(location));
        }
        if let Some(queries) = &self.queries {
            if !queries.is_empty() {
                let mut query_table = toml::value::Table::new();
                for (path, content) in queries {
                    query_table.insert(
                        path.to_slash_lossy().into_owned(),
                        toml::Value::String(content.clone()),
                    );
                }
                table.insert("queries".to_string(), toml::Value::Table(query_table));
            }
        }
        Ok(toml::Value::Table(table))
    }
}

impl Serialize for Spec {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        self.to_toml_value()
            .map_err(serde::ser::Error::custom)?
            .serialize(serializer)
    }
}

impl TryFrom<super::Spec> for Spec {
    type Error = String;

    fn try_from(build: super::Spec) -> Result<Self, Self::Error> {
        let mut result = Spec {
            build_type: Some(Type::None),
            builtin_spec: None,
            makefile: None,
            make_build_target: None,
            build_pass: None,
            make_install_target: None,
            install_pass: None,
            make_build_variables: None,
            make_install_variables: None,
            variables: None,
            cmake_lists_content: None,
            build_command: None,
            install_command: None,
            install: if build.install.to_toml_table()?.is_empty() {
                None
            } else {
                Some(build.install)
            },
            copy_directories: if build.copy_directories.is_empty() {
                None
            } else {
                Some(build.copy_directories)
            },
            patches: if build.patches.is_empty() {
                None
            } else {
                Some(build.patches)
            },
            target_path: None,
            default_features: None,
            features: None,
            cargo_extra_args: None,
            package: None,
            include: None,
            lang: None,
            parser: None,
            generate: None,
            location: None,
            queries: None,
        };

        match build.backend {
            Some(super::backend::Spec::Builtin(builtin)) => {
                result.build_type = Some(Type::Builtin);
                result.builtin_spec = Some(
                    builtin
                        .modules
                        .into_iter()
                        .map(|(module, spec)| {
                            (
                                serde_util::LuaTableKey::StringKey(module.as_str().to_string()),
                                spec.into(),
                            )
                        })
                        .collect(),
                );
            }
            Some(super::backend::Spec::Make(make)) => {
                result.build_type = Some(Type::Make);
                let default = super::backend::Make::default();
                if make.makefile != default.makefile {
                    result.makefile = Some(make.makefile);
                }
                if make.build_target.is_some() {
                    result.make_build_target = make.build_target;
                }
                if make.build_pass != default.build_pass {
                    result.build_pass = Some(make.build_pass);
                }
                if make.install_target != default.install_target {
                    result.make_install_target = Some(make.install_target);
                }
                if make.install_pass != default.install_pass {
                    result.install_pass = Some(make.install_pass);
                }
                if !make.build_variables.is_empty() {
                    result.make_build_variables = Some(make.build_variables);
                }
                if !make.install_variables.is_empty() {
                    result.make_install_variables = Some(make.install_variables);
                }
                if !make.variables.is_empty() {
                    result.variables = Some(make.variables);
                }
            }
            Some(super::backend::Spec::CMake(cmake)) => {
                result.build_type = Some(Type::CMake);
                result.cmake_lists_content = cmake.cmake_lists_content;
                if !cmake.build_pass {
                    result.build_pass = Some(false);
                }
                if !cmake.install_pass {
                    result.install_pass = Some(false);
                }
                if !cmake.variables.is_empty() {
                    result.variables = Some(cmake.variables);
                }
            }
            Some(super::backend::Spec::Command(command)) => {
                result.build_type = Some(Type::Command);
                result.build_command = command.build_command;
                result.install_command = command.install_command;
            }
            Some(super::backend::Spec::LuaRock(backend)) => {
                result.build_type = Some(Type::LuaRock(backend));
            }
            Some(super::backend::Spec::RustMlua(rust_mlua)) => {
                result.build_type = Some(Type::RustMlua);
                result.builtin_spec = Some(
                    rust_mlua
                        .modules
                        .into_iter()
                        .map(|(module, library)| {
                            (
                                serde_util::LuaTableKey::StringKey(module),
                                ModuleSpec::SourcePath(PathBuf::from(rust_library_name(&library))),
                            )
                        })
                        .collect(),
                );
                if rust_mlua.target_path.as_path() != Path::new("target") {
                    result.target_path = Some(rust_mlua.target_path);
                }
                if !rust_mlua.default_features {
                    result.default_features = Some(false);
                }
                if !rust_mlua.features.is_empty() {
                    result.features = Some(rust_mlua.features);
                }
                if !rust_mlua.cargo_extra_args.is_empty() {
                    result.cargo_extra_args = Some(rust_mlua.cargo_extra_args);
                }
                if !rust_mlua.include.is_empty() {
                    result.include = Some(
                        rust_mlua
                            .include
                            .into_iter()
                            .map(|(source, destination)| {
                                (
                                    serde_util::LuaTableKey::StringKey(
                                        source.to_string_lossy().into_owned(),
                                    ),
                                    destination,
                                )
                            })
                            .collect(),
                    );
                }
            }
            Some(super::backend::Spec::RustBinary(rust_binary)) => {
                result.build_type = Some(Type::RustBinary);
                result.package = rust_binary.package;
                if !rust_binary.features.is_empty() {
                    result.features = Some(rust_binary.features);
                }
            }
            Some(super::backend::Spec::TreesitterParser(parser)) => {
                result.build_type = Some(Type::TreesitterParser);
                result.lang = Some(parser.lang);
                if !parser.parser {
                    result.parser = Some(false);
                }
                if parser.generate {
                    result.generate = Some(true);
                }
                result.location = parser.location;
                if !parser.queries.is_empty() {
                    result.queries = Some(parser.queries);
                }
            }
            Some(super::backend::Spec::Source) => {
                result.build_type = Some(Type::Source);
            }
            None => {
                result.build_type = Some(Type::None);
            }
        }
        Ok(result)
    }
}

fn rust_library_name(path: &std::path::Path) -> String {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    name.strip_prefix(std::env::consts::DLL_PREFIX)
        .unwrap_or(&name)
        .to_string()
}

impl platform::PartialOverride for Spec {
    type Err = Error;

    fn apply_overrides(&self, override_spec: &Self) -> Result<Self, Self::Err> {
        override_build_spec_internal(self, override_spec).map_err(Into::into)
    }
}

fn override_build_spec_internal(
    base: &Spec,
    override_spec: &Spec,
) -> Result<Spec, AmbiguousOverrideError> {
    Ok(Spec {
        build_type: override_opt(&override_spec.build_type, &base.build_type),
        builtin_spec: match (
            override_spec.builtin_spec.clone(),
            base.builtin_spec.clone(),
        ) {
            (Some(override_val), Some(base_spec_map)) => {
                Some(base_spec_map.into_iter().chain(override_val).try_fold(
                    HashMap::default(),
                    |mut acc: HashMap<serde_util::LuaTableKey, ModuleSpec>,
                     (k, module_spec_override)|
                     -> Result<
                        HashMap<serde_util::LuaTableKey, ModuleSpec>,
                        AmbiguousOverrideError,
                    > {
                        let overridden = match acc.get(&k) {
                            None => module_spec_override,
                            Some(base_module_spec) => {
                                base_module_spec.apply_overrides(&module_spec_override)?
                            }
                        };
                        acc.insert(k, overridden);
                        Ok(acc)
                    },
                )?)
            }
            (override_val @ Some(_), _) => override_val,
            (_, base_val @ Some(_)) => base_val,
            _ => None,
        },
        makefile: override_opt(&override_spec.makefile, &base.makefile),
        make_build_target: override_opt(&override_spec.make_build_target, &base.make_build_target),
        build_pass: override_opt(&override_spec.build_pass, &base.build_pass),
        make_install_target: override_opt(
            &override_spec.make_install_target,
            &base.make_install_target,
        ),
        install_pass: override_opt(&override_spec.install_pass, &base.install_pass),
        make_build_variables: merge_map_opts(
            &override_spec.make_build_variables,
            &base.make_build_variables,
        ),
        make_install_variables: merge_map_opts(
            &override_spec.make_install_variables,
            &base.make_build_variables,
        ),
        variables: merge_map_opts(&override_spec.variables, &base.variables),
        cmake_lists_content: override_opt(
            &override_spec.cmake_lists_content,
            &base.cmake_lists_content,
        ),
        build_command: override_opt(&override_spec.build_command, &base.build_command),
        install_command: override_opt(&override_spec.install_command, &base.install_command),
        install: override_opt(&override_spec.install, &base.install),
        copy_directories: match (
            override_spec.copy_directories.clone(),
            base.copy_directories.clone(),
        ) {
            (Some(override_vec), Some(base_vec)) => {
                let merged: Vec<PathBuf> =
                    base_vec.into_iter().chain(override_vec).unique().collect();
                Some(merged)
            }
            (None, base_vec @ Some(_)) => base_vec,
            (override_vec @ Some(_), None) => override_vec,
            _ => None,
        },
        patches: override_opt(&override_spec.patches, &base.patches),
        target_path: override_opt(&override_spec.target_path, &base.target_path),
        default_features: override_opt(&override_spec.default_features, &base.default_features),
        features: override_opt(&override_spec.features, &base.features),
        cargo_extra_args: override_opt(&override_spec.cargo_extra_args, &base.cargo_extra_args),
        package: override_opt(&override_spec.package, &base.package),
        include: merge_map_opts(&override_spec.include, &base.include),
        lang: override_opt(&override_spec.lang, &base.lang),
        parser: override_opt(&override_spec.parser, &base.parser),
        generate: override_opt(&override_spec.generate, &base.generate),
        location: override_opt(&override_spec.location, &base.location),
        queries: merge_map_opts(&override_spec.queries, &base.queries),
    })
}

fn override_opt<T: Clone>(override_opt: &Option<T>, base: &Option<T>) -> Option<T> {
    match override_opt.clone() {
        override_val @ Some(_) => override_val,
        None => base.clone(),
    }
}

fn merge_map_opts<K, V>(
    override_map: &Option<HashMap<K, V>>,
    base_map: &Option<HashMap<K, V>>,
) -> Option<HashMap<K, V>>
where
    K: Clone,
    K: Eq,
    K: std::hash::Hash,
    V: Clone,
{
    match (override_map.clone(), base_map.clone()) {
        (Some(override_map), Some(base_map)) => {
            Some(base_map.into_iter().chain(override_map).collect())
        }
        (_, base_map @ Some(_)) => base_map,
        (override_map @ Some(_), _) => override_map,
        _ => None,
    }
}

/// Maps `build.type` to an enum.
#[derive(Debug, PartialEq, Deserialize, Clone)]
#[serde(rename_all = "lowercase", remote = "Type")]
#[derive(Default)]
pub(crate) enum Type {
    /// "builtin" or "module"
    #[default]
    Builtin,
    /// "make"
    Make,
    /// "cmake"
    CMake,
    /// "command"
    Command,
    /// "none"
    None,
    /// external Lua rock
    LuaRock(String),
    #[serde(rename = "rust-mlua")]
    RustMlua,
    #[serde(rename = "rust-binary")]
    RustBinary,
    #[serde(rename = "treesitter-parser")]
    TreesitterParser,
    Source,
}

impl Type {
    pub(crate) fn luarocks_build_backend(&self) -> Option<lua_dependency::Spec> {
        match self {
            &Type::Builtin
            | &Type::Make
            | &Type::CMake
            | &Type::Command
            | &Type::None
            | &Type::Source => None,
            Type::LuaRock(s) => Some(package::Name::new(format!("luarocks-build-{s}")).into()),
            &Type::RustMlua => unsafe {
                Some(
                    package::Req::parse("luarocks-build-rust-mlua >= 0.2.6")
                        .unwrap_unchecked()
                        .into(),
                )
            },
            &Type::RustBinary => unsafe {
                Some(
                    package::Req::parse("luarocks-build-rust-binary >= 4.0.0")
                        .unwrap_unchecked()
                        .into(),
                )
            },
            &Type::TreesitterParser => {
                Some(package::Name::new("luarocks-build-treesitter-parser >= 6.1.0".into()).into())
            } // IMPORTANT: If adding another luarocks build backend,
              // make sure to also add it to the filters in `pipeline::resolve`.
        }
    }
}

// Special Deserialize case for Type:
// Both "module" and "builtin" map to `Builtin`
impl<'de> Deserialize<'de> for Type {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        if s == "builtin" || s == "module" {
            Ok(Self::Builtin)
        } else {
            match Self::deserialize(s.clone().into_deserializer()) {
                Err(_) => Ok(Self::LuaRock(s)),
                ok => ok,
            }
        }
    }
}

impl Display for Type {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Type::Builtin => write!(f, "builtin"),
            Type::Make => write!(f, "make"),
            Type::CMake => write!(f, "cmake"),
            Type::Command => write!(f, "command"),
            Type::None => write!(f, "none"),
            Type::LuaRock(s) => write!(f, "{s}"),
            Type::RustMlua => write!(f, "rust-mlua"),
            Type::RustBinary => write!(f, "rust-binary"),
            Type::TreesitterParser => write!(f, "treesitter-parser"),
            Type::Source => write!(f, "source"),
        }
    }
}

impl display::AsLuaValue for Type {
    fn display_lua_value(&self) -> display::LuaValue {
        display::LuaValue::String(self.to_string())
    }
}
