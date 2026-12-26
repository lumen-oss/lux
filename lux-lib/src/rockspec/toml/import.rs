use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use miette::Diagnostic;
use path_slash::PathExt;
use thiserror::Error;
use toml_edit::{value, Array, DocumentMut, Item, Table};

use crate::git::Ref;
use crate::package::version::VersionReq;
use crate::project::{TomlDeError, TOML_FILE_NAME};
use crate::rockspec::{
    self, build, deploy, description, lua, lua_dependency, platform, source, test, Rockspec,
};
use crate::ROCKSPEC_FUEL_LIMIT;

use super::Partial;

#[derive(Debug, Error, Diagnostic)]
#[non_exhaustive]
pub enum ImportError {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Rockspec(#[from] lua::Error),
    #[error("error while evaluating rockspec: {0}")]
    RockspecEvaluation(String),
    #[error("rockspec field `{field}` cannot be imported")]
    #[diagnostic(help("{reason}"))]
    UnsupportedField { field: String, reason: String },
    #[error("duplicate {kind} dependency '{package}'")]
    DuplicateDependency { kind: &'static str, package: String },
    #[error(transparent)]
    #[diagnostic(transparent)]
    InvalidToml(#[from] TomlDeError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    InvalidProject(#[from] rockspec::toml::Error),
}

fn unsupported(field: impl Into<String>, reason: impl Into<String>) -> ImportError {
    ImportError::UnsupportedField {
        field: field.into(),
        reason: reason.into(),
    }
}

pub fn rockspec_to_lux_toml(rockspec_content: &str) -> Result<String, ImportError> {
    let rockspec = lua::Remote::new(rockspec_content)?;

    if let Some(field) = source_checksum_field(rockspec_content)? {
        return Err(unsupported(
            "source",
            format!("checksum field `{field}` has no lux.toml equivalent"),
        ));
    }

    reject_platform_overrides("source", rockspec.source())?;

    let mut document = DocumentMut::new();

    document.insert("package", value(rockspec.package().to_string()));
    document.insert("version", value(rockspec.version().to_string()));
    document.insert("lua", value(version_req_string(rockspec.lua())));

    if let Some(format) = rockspec.format() {
        document.insert("rockspec_format", value(format.to_string()));
    }

    if let Some(table) = description_table(rockspec.description()) {
        document.insert("description", Item::Table(table));
    }

    if let Some(table) = supported_platforms_table(rockspec.supported_platforms()) {
        document.insert("supported_platforms", Item::Table(table));
    }

    insert_nonempty_table(
        &mut document,
        "dependencies",
        dependency_table(&rockspec.dependencies().default, "dependencies")?,
    );
    insert_nonempty_table(
        &mut document,
        "build_dependencies",
        dependency_table(&rockspec.build_dependencies().default, "build_dependencies")?,
    );
    insert_nonempty_table(
        &mut document,
        "external_dependencies",
        external_dependencies_table(&rockspec.external_dependencies().default),
    );
    insert_nonempty_table(
        &mut document,
        "test_dependencies",
        dependency_table(&rockspec.test_dependencies().default, "test_dependencies")?,
    );

    if let Some(table) = source_table(&rockspec)? {
        document.insert("source", Item::Table(table));
    }

    document.insert(
        "build",
        Item::Table(build_table(&rockspec.build().default)?),
    );

    if let Some(table) = test_table(&rockspec.test().default) {
        document.insert("test", Item::Table(table));
    }

    if let Some(table) = deploy_table(&rockspec.deploy().default) {
        document.insert("deploy", Item::Table(table));
    }

    insert_nonempty_table(
        &mut document,
        "platforms",
        platform_overrides_table(&rockspec)?,
    );

    let toml = document.to_string();
    let parsed = Partial::new(TOML_FILE_NAME, &toml, PathBuf::new())?;
    parsed.into_local()?;

    Ok(toml)
}

fn insert_nonempty_table(document: &mut DocumentMut, key: &str, table: Table) {
    if !table.is_empty() {
        document.insert(key, Item::Table(table));
    }
}

fn version_req_string(req: &VersionReq) -> String {
    if req.is_any() {
        "*".to_string()
    } else {
        req.to_string()
    }
}

fn path_string(path: &Path) -> String {
    path.to_slash_lossy().into_owned()
}

fn string_array(items: impl IntoIterator<Item = String>) -> Item {
    let mut array = Array::new();
    for item in items {
        array.push(item);
    }
    value(array)
}

fn string_table(entries: impl IntoIterator<Item = (String, String)>) -> Table {
    let mut entries: Vec<_> = entries.into_iter().collect();
    entries.sort_by(|(a, _), (b, _)| a.cmp(b));

    let mut table = Table::new();
    for (key, value) in entries {
        table.insert(&key, toml_edit::value(value));
    }
    table
}

fn reject_platform_overrides<T>(
    field: &str,
    per_platform: &rockspec::PerPlatform<T>,
) -> Result<(), ImportError> {
    if let Some(platform) = per_platform
        .per_platform
        .keys()
        .map(ToString::to_string)
        .min()
    {
        return Err(unsupported(
            field,
            format!(
                "platform overrides for '{field}' have no lux.toml equivalent (found '{platform}')"
            ),
        ));
    }
    Ok(())
}

fn platform_overrides_table(rockspec: &lua::Remote) -> Result<Table, ImportError> {
    let mut platforms = BTreeMap::<String, Table>::new();

    for (identifier, dependencies) in &rockspec.dependencies().per_platform {
        platforms.entry(identifier.to_string()).or_default().insert(
            "dependencies",
            Item::Table(dependency_table(dependencies, "platforms.dependencies")?),
        );
    }
    for (identifier, dependencies) in &rockspec.build_dependencies().per_platform {
        platforms.entry(identifier.to_string()).or_default().insert(
            "build_dependencies",
            Item::Table(dependency_table(
                dependencies,
                "platforms.build_dependencies",
            )?),
        );
    }
    for (identifier, dependencies) in &rockspec.external_dependencies().per_platform {
        platforms.entry(identifier.to_string()).or_default().insert(
            "external_dependencies",
            Item::Table(external_dependencies_table(dependencies)),
        );
    }
    for (identifier, dependencies) in &rockspec.test_dependencies().per_platform {
        platforms.entry(identifier.to_string()).or_default().insert(
            "test_dependencies",
            Item::Table(dependency_table(
                dependencies,
                "platforms.test_dependencies",
            )?),
        );
    }
    for (identifier, build) in &rockspec.build().per_platform {
        platforms
            .entry(identifier.to_string())
            .or_default()
            .insert("build", Item::Table(build_table(build)?));
    }
    for (identifier, test) in &rockspec.test().per_platform {
        if let Some(table) = test_table(test) {
            platforms
                .entry(identifier.to_string())
                .or_default()
                .insert("test", Item::Table(table));
        }
    }
    for (identifier, deploy) in &rockspec.deploy().per_platform {
        if let Some(table) = deploy_table(deploy) {
            platforms
                .entry(identifier.to_string())
                .or_default()
                .insert("deploy", Item::Table(table));
        }
    }

    let mut table = Table::new();
    for (identifier, overrides) in platforms {
        table.insert(&identifier, Item::Table(overrides));
    }
    Ok(table)
}

fn description_table(description: &description::Spec) -> Option<Table> {
    if *description == description::Spec::default() {
        return None;
    }

    let mut table = Table::new();
    if let Some(summary) = &description.summary {
        table.insert("summary", value(summary));
    }
    if let Some(detailed) = &description.detailed {
        table.insert("detailed", value(detailed));
    }
    if let Some(license) = &description.license {
        table.insert("license", value(license));
    }
    if let Some(homepage) = &description.homepage {
        table.insert("homepage", value(homepage.to_string()));
    }
    if let Some(issues_url) = &description.issues_url {
        table.insert("issues_url", value(issues_url.to_string()));
    }
    if let Some(maintainer) = &description.maintainer {
        table.insert("maintainer", value(maintainer));
    }
    if !description.labels.is_empty() {
        table.insert("labels", string_array(description.labels.clone()));
    }
    Some(table)
}

fn supported_platforms_table(platforms: &platform::Support) -> Option<Table> {
    if *platforms == platform::Support::default() {
        return None;
    }

    let mut entries: Vec<_> = platforms
        .platforms()
        .iter()
        .map(|(identifier, supported)| (identifier.to_string(), *supported))
        .collect();
    entries.sort_by(|(a, _), (b, _)| a.cmp(b));

    let mut table = Table::new();
    for (identifier, supported) in entries {
        table.insert(&identifier, value(supported));
    }
    Some(table)
}

fn dependency_table(
    dependencies: &[lua_dependency::Spec],
    kind: &'static str,
) -> Result<Table, ImportError> {
    let mut entries = BTreeMap::new();

    for dependency in dependencies {
        let name = dependency.name().to_string();
        if dependency.source().is_some() {
            return Err(unsupported(
                format!("{kind}.{name}"),
                "dependency sources are not supported in rockspecs",
            ));
        }
        if entries
            .insert(name.clone(), version_req_string(dependency.version_req()))
            .is_some()
        {
            return Err(ImportError::DuplicateDependency {
                kind,
                package: name,
            });
        }
    }

    Ok(string_table(entries))
}

fn external_dependencies_table(
    dependencies: &HashMap<String, rockspec::external_dependency::Spec>,
) -> Table {
    let entries: BTreeMap<_, _> = dependencies.iter().collect();

    let mut table = Table::new();
    for (name, dependency) in entries {
        let mut dependency_table = Table::new();
        if let Some(header) = &dependency.header {
            dependency_table.insert("header", value(path_string(header)));
        }
        if let Some(library) = &dependency.library {
            dependency_table.insert("library", value(path_string(library)));
        }
        table.insert(name, Item::Table(dependency_table));
    }
    table
}

fn source_table(rockspec: &lua::Remote) -> Result<Option<Table>, ImportError> {
    let remote = &rockspec.source().default;

    let (url, tag, branch) = match &remote.source_spec {
        source::Spec::Git(git) => {
            let (tag, branch) = match &git.git_ref {
                Some(Ref::Tag(tag)) => (Some(tag.clone()), None),
                Some(Ref::Branch(branch)) => (None, Some(branch.clone())),
                None => (None, None),
            };
            (format!("git+{}", git.url), tag, branch)
        }
        source::Spec::Url(url) => (url.to_string(), None, None),
        source::Spec::File(path) => (format!("file://{}", path_string(path)), None, None),
        source::Spec::Wally(_) => {
            return Err(unsupported(
                "source",
                "Wally sources are not supported in rockspecs",
            ));
        }
    };

    let url_key = match rockspec.version() {
        crate::package::Version::SemVer(_) => "url",
        crate::package::Version::DevVer(_) => "dev",
        crate::package::Version::StringVer(_) => {
            return Err(unsupported(
                "version",
                "non-SemVer and non-dev versions cannot generate a source template",
            ));
        }
    };

    let mut table = Table::new();
    table.insert(url_key, value(url));
    if let Some(file) = &remote.archive_name {
        table.insert("file", value(path_string(file)));
    }
    if let Some(dir) = &remote.unpack_dir {
        table.insert("dir", value(path_string(dir)));
    }
    if let Some(tag) = tag {
        table.insert("tag", value(tag));
    }
    if let Some(branch) = branch {
        table.insert("branch", value(branch));
    }

    Ok(Some(table))
}

fn build_table(build: &build::Spec) -> Result<Table, ImportError> {
    let mut table = Table::new();
    let mut nested_tables: Vec<(&'static str, Table)> = Vec::new();

    let build_type =
        match &build.backend {
            Some(build::backend::Spec::Builtin(builtin)) => {
                let mut modules = Table::new();
                let mut entries: Vec<_> = builtin.modules.iter().collect();
                entries.sort_by(|(a, _), (b, _)| a.as_str().cmp(b.as_str()));
                for (module, spec) in entries {
                    modules.insert(module.as_str(), module_spec_item(spec));
                }
                nested_tables.push(("modules", modules));
                "builtin"
            }
            Some(build::backend::Spec::Make(make)) => {
                let defaults = build::backend::Make::default();
                if make.makefile != defaults.makefile {
                    table.insert("makefile", value(path_string(&make.makefile)));
                }
                if let Some(build_target) = &make.build_target {
                    table.insert("build_target", value(build_target));
                }
                if make.build_pass != defaults.build_pass {
                    table.insert("build_pass", value(make.build_pass));
                }
                if make.install_target != defaults.install_target {
                    table.insert("install_target", value(&make.install_target));
                }
                if make.install_pass != defaults.install_pass {
                    table.insert("install_pass", value(make.install_pass));
                }
                push_string_map(&mut nested_tables, "build_variables", &make.build_variables);
                push_string_map(
                    &mut nested_tables,
                    "install_variables",
                    &make.install_variables,
                );
                push_string_map(&mut nested_tables, "variables", &make.variables);
                "make"
            }
            Some(build::backend::Spec::CMake(cmake)) => {
                if let Some(cmake_lists_content) = &cmake.cmake_lists_content {
                    table.insert("cmake", value(cmake_lists_content));
                }
                if !cmake.build_pass {
                    table.insert("build_pass", value(false));
                }
                if !cmake.install_pass {
                    table.insert("install_pass", value(false));
                }
                push_string_map(&mut nested_tables, "variables", &cmake.variables);
                "cmake"
            }
            Some(build::backend::Spec::Command(command)) => {
                if let Some(build_command) = &command.build_command {
                    table.insert("build_command", value(build_command));
                }
                if let Some(install_command) = &command.install_command {
                    table.insert("install_command", value(install_command));
                }
                "command"
            }
            Some(build::backend::Spec::LuaRock(build_type)) => build_type.as_str(),
            Some(build::backend::Spec::RustMlua(rust_mlua)) => {
                if rust_mlua.target_path.as_path() != Path::new("target") {
                    table.insert("target_path", value(path_string(&rust_mlua.target_path)));
                }
                if !rust_mlua.default_features {
                    table.insert("default_features", value(false));
                }
                if !rust_mlua.features.is_empty() {
                    table.insert("features", string_array(rust_mlua.features.clone()));
                }
                if !rust_mlua.cargo_extra_args.is_empty() {
                    table.insert(
                        "cargo_extra_args",
                        string_array(rust_mlua.cargo_extra_args.clone()),
                    );
                }

                let mut modules = Table::new();
                let module_entries: BTreeMap<_, _> = rust_mlua.modules.iter().collect();
                for (module, library) in module_entries {
                    modules.insert(module, value(rust_library_name(library)));
                }
                nested_tables.push(("modules", modules));

                let include =
                    string_table(rust_mlua.include.iter().map(|(source, destination)| {
                        (path_string(source), path_string(destination))
                    }));
                if !include.is_empty() {
                    nested_tables.push(("include", include));
                }
                "rust-mlua"
            }
            Some(build::backend::Spec::RustBinary(rust_binary)) => {
                if let Some(package) = &rust_binary.package {
                    table.insert("package", value(package));
                }
                if !rust_binary.features.is_empty() {
                    table.insert("features", string_array(rust_binary.features.clone()));
                }
                "rust-binary"
            }
            Some(build::backend::Spec::TreesitterParser(parser)) => {
                table.insert("lang", value(&parser.lang));
                if !parser.parser {
                    table.insert("parser", value(false));
                }
                if parser.generate {
                    table.insert("generate", value(true));
                }
                if let Some(location) = &parser.location {
                    table.insert("location", value(path_string(location)));
                }
                if !parser.queries.is_empty() {
                    let queries = string_table(
                        parser
                            .queries
                            .iter()
                            .map(|(path, query)| (path_string(path), query.clone())),
                    );
                    nested_tables.push(("queries", queries));
                }
                "treesitter-parser"
            }
            Some(build::backend::Spec::Source) => "source",
            None => "none",
        };

    table.insert("type", value(build_type));

    if !build.copy_directories.is_empty() {
        table.insert(
            "copy_directories",
            string_array(build.copy_directories.iter().map(|path| path_string(path))),
        );
    }

    for (name, nested) in nested_tables {
        table.insert(name, Item::Table(nested));
    }

    let install = install_table(&build.install)?;
    if !install.is_empty() {
        table.insert("install", Item::Table(install));
    }

    if !build.patches.is_empty() {
        let patches = string_table(
            build
                .patches
                .iter()
                .map(|(path, patch)| (path_string(path), patch.clone())),
        );
        table.insert("patches", Item::Table(patches));
    }

    Ok(table)
}

fn module_spec_item(spec: &build::backend::ModuleSpec) -> Item {
    match spec {
        build::backend::ModuleSpec::SourcePath(path) => value(path_string(path)),
        build::backend::ModuleSpec::SourcePaths(paths) => {
            string_array(paths.iter().map(|path| path_string(path)))
        }
        build::backend::ModuleSpec::ModulePaths(paths) => {
            let mut table = Table::new();
            table.insert(
                "sources",
                string_array(paths.sources.iter().map(|path| path_string(path))),
            );
            if !paths.libraries.is_empty() {
                table.insert(
                    "libraries",
                    string_array(paths.libraries.iter().map(|path| path_string(path))),
                );
            }
            if !paths.defines.is_empty() {
                table.insert(
                    "defines",
                    string_array(paths.defines.iter().map(|(name, value)| match value {
                        Some(value) => format!("{name}={value}"),
                        None => name.clone(),
                    })),
                );
            }
            if !paths.incdirs.is_empty() {
                table.insert(
                    "incdirs",
                    string_array(paths.incdirs.iter().map(|path| path_string(path))),
                );
            }
            if !paths.libdirs.is_empty() {
                table.insert(
                    "libdirs",
                    string_array(paths.libdirs.iter().map(|path| path_string(path))),
                );
            }
            Item::Table(table)
        }
    }
}

fn push_string_map(
    nested_tables: &mut Vec<(&'static str, Table)>,
    name: &'static str,
    map: &HashMap<String, String>,
) {
    if !map.is_empty() {
        nested_tables.push((
            name,
            string_table(map.iter().map(|(key, value)| (key.clone(), value.clone()))),
        ));
    }
}

fn install_table(install: &build::Install) -> Result<Table, ImportError> {
    let mut table = Table::new();

    if !install.lua.is_empty() {
        let mut entries: Vec<_> = install.lua.iter().collect();
        entries.sort_by(|(a, _), (b, _)| a.as_str().cmp(b.as_str()));
        let mut lua = Table::new();
        for (module, path) in entries {
            lua.insert(module.as_str(), value(path_string(path)));
        }
        table.insert("lua", Item::Table(lua));
    }

    if !install.lib.is_empty() {
        let mut entries: Vec<_> = install
            .lib
            .iter()
            .map(|(target, path)| {
                let key = match target {
                    build::LibTarget::Module(module) => module.as_str().to_string(),
                    build::LibTarget::File(name) => {
                        return Err(unsupported(
                            "build.install.lib",
                            format!(
                                "file install entry '{name}' cannot be represented in lux.toml"
                            ),
                        ));
                    }
                };
                Ok((key, path_string(path)))
            })
            .collect::<Result<Vec<_>, ImportError>>()?;
        entries.sort_by(|(a, _), (b, _)| a.cmp(b));
        let mut lib = Table::new();
        for (key, path) in entries {
            lib.insert(&key, value(path));
        }
        table.insert("lib", Item::Table(lib));
    }

    if !install.conf.is_empty() {
        table.insert(
            "conf",
            Item::Table(string_table(
                install
                    .conf
                    .iter()
                    .map(|(key, path)| (key.clone(), path_string(path))),
            )),
        );
    }

    if !install.bin.is_empty() {
        table.insert(
            "bin",
            Item::Table(string_table(
                install
                    .bin
                    .iter()
                    .map(|(key, path)| (key.clone(), path_string(path))),
            )),
        );
    }

    Ok(table)
}

fn rust_library_name(path: &Path) -> String {
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    name.strip_prefix(std::env::consts::DLL_PREFIX)
        .unwrap_or(&name)
        .to_string()
}

fn test_table(spec: &test::Spec) -> Option<Table> {
    let mut table = Table::new();
    let (test_type, flags): (&str, Option<&Vec<String>>) = match spec {
        test::Spec::AutoDetect => return None,
        test::Spec::Busted(busted) => ("busted", Some(busted.flags())),
        test::Spec::BustedNlua(busted) => ("busted-nlua", Some(busted.flags())),
        test::Spec::Tiniest => ("tiniest", None),
        test::Spec::Command(command) => {
            table.insert("command", value(command.command()));
            ("command", Some(command.flags()))
        }
        test::Spec::Script(script) => {
            table.insert("script", value(path_string(script.script())));
            ("command", Some(script.flags()))
        }
    };
    table.insert("type", value(test_type));
    if let Some(flags) = flags {
        if !flags.is_empty() {
            table.insert("flags", string_array(flags.clone()));
        }
    }
    Some(table)
}

fn deploy_table(spec: &deploy::Spec) -> Option<Table> {
    if *spec == deploy::Spec::default() {
        return None;
    }
    let mut table = Table::new();
    table.insert("wrap_bin_scripts", value(spec.wrap_bin_scripts));
    Some(table)
}

fn source_checksum_field(rockspec_content: &str) -> Result<Option<String>, ImportError> {
    let mut runtime = ottavino::Lua::core();
    let result: Result<Option<String>, ImportError> = runtime
        .try_enter(|ctx| {
            let closure = ottavino::Closure::load(ctx, None, rockspec_content.as_bytes())?;
            let executor = ottavino::Executor::start(ctx, closure.into(), ());
            let output = executor.step(ctx, &mut ottavino::Fuel::with(ROCKSPEC_FUEL_LIMIT))?;
            if !output {
                return Ok(Err(ImportError::RockspecEvaluation(
                    "rockspec evaluation exceeded the fuel limit".to_string(),
                )));
            }
            let source = ctx.globals().get_value(ctx, "source");
            Ok(Ok(find_checksum_field(source)))
        })
        .map_err(|err| ImportError::RockspecEvaluation(err.to_string()))?;
    result
}

fn find_checksum_field(value: ottavino::Value) -> Option<String> {
    let ottavino::Value::Table(table) = value else {
        return None;
    };
    for (key, value) in table.iter() {
        if let ottavino::Value::String(key) = key {
            if let Ok(key) = key.to_str() {
                if matches!(key, "md5" | "sha256" | "hash") {
                    return Some(key.to_string());
                }
            }
        }
        if let Some(found) = find_checksum_field(value) {
            return Some(found);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rockspec::{self, Rockspec};

    fn import_and_validate(rockspec: &str) -> (String, rockspec::toml::Local) {
        let toml = rockspec_to_lux_toml(rockspec).unwrap();
        let partial = Partial::new(TOML_FILE_NAME, &toml, PathBuf::new()).unwrap();
        let local = partial.into_local().unwrap();
        (toml, local)
    }

    fn assert_build_roundtrip(rockspec: &str) {
        let (_, local) = import_and_validate(rockspec);
        let original = lua::Remote::new(rockspec).unwrap();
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
        let reparsed = lua::Remote::new(&generated).unwrap();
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
    fn rejects_source_platform_overrides() {
        let rockspec = r#"
package = "foo"
version = "1.0-1"
source = {
    url = "https://example.com/foo-1.0.tar.gz",
    platforms = {
        linux = { url = "https://example.com/foo-1.0-linux.tar.gz" },
    },
}
build = { type = "builtin" }
"#;
        let error = rockspec_to_lux_toml(rockspec).unwrap_err();
        assert!(matches!(
            error,
            ImportError::UnsupportedField { field, .. } if field == "source"
        ));
    }

    #[test]
    fn rejects_source_checksum() {
        let rockspec = r#"
package = "foo"
version = "1.0-1"
source = {
    url = "https://example.com/foo-1.0.tar.gz",
    md5 = "deadbeef",
}
build = { type = "builtin" }
"#;
        let error = rockspec_to_lux_toml(rockspec).unwrap_err();
        assert!(matches!(
            error,
            ImportError::UnsupportedField { field, reason }
                if field == "source" && reason.contains("md5")
        ));
    }

    #[test]
    fn rejects_file_library_install() {
        let rockspec = format!(
            r#"
package = "foo"
version = "1.0-1"
{SOURCE}
build = {{
    type = "builtin",
    modules = {{ foo = "src/foo.lua" }},
    install = {{ lib = {{ "libfoo.so" }} }},
}}
"#
        );
        let error = rockspec_to_lux_toml(&rockspec).unwrap_err();
        assert!(matches!(
            error,
            ImportError::UnsupportedField { field, .. } if field == "build.install.lib"
        ));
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
        let error = rockspec_to_lux_toml(&rockspec).unwrap_err();
        assert!(matches!(
            error,
            ImportError::DuplicateDependency { kind: "dependencies", package }
                if package == "foo"
        ));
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
        assert_eq!(
            rockspec_to_lux_toml(&rockspec).unwrap(),
            rockspec_to_lux_toml(&rockspec).unwrap()
        );
    }
}
