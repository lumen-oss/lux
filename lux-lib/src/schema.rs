use schemars::{schema_for, JsonSchema};
use serde_json::{Map, Value};

use crate::config;
use crate::rockspec;

/// The JSON Schema for the Lux `config.toml` file.
pub fn config() -> schemars::Schema {
    let mut schema = schema_for!(config::Builder);
    schema.insert("title".to_string(), "config.toml".into());
    schema.insert(
        "description".to_string(),
        "Configuration for Lux, \
         located at the path reported by `lx config`."
            .into(),
    );
    schema
}

/// The JSON Schema for the Lux `lux.toml` project manifest.
pub fn lux_toml() -> schemars::Schema {
    let mut schema = schema_for!(rockspec::toml::Partial);
    schema.insert("title".to_string(), "lux.toml".into());
    schema.insert(
        "description".to_string(),
        r#"The TOML manifest for a Lux project.

`lux.toml` represents a subset of the
[Lua rockspec format](https://github.com/luarocks/luarocks/blob/main/docs/rockspec_format.md)
in TOML.
Top-level fields apply to every platform.
The `platforms` table maps platform identifiers to overrides for fields that vary by platform.
Fields omitted from an override inherit the corresponding top-level field."#
            .into(),
    );
    schema
}

/// Render a JSON Schema as Markdown.
pub fn to_markdown(schema: &schemars::Schema) -> String {
    let value = serde_json::to_value(schema).unwrap_or(Value::Null);
    let mut out = String::new();
    let defs = definitions(&value);

    if let Some(title) = value.get("title").and_then(Value::as_str) {
        out.push_str("# ");
        out.push_str(title);
        out.push('\n');
    }
    if let Some(desc) = value.get("description").and_then(Value::as_str) {
        out.push('\n');
        out.push_str(desc);
        out.push('\n');
    }

    if let Some(props) = value.get("properties").and_then(Value::as_object) {
        out.push('\n');
        render_properties(&mut out, props, &defs, 2);
    }

    out
}

/// Resolve the map of named subschemas (`definitions` or `$defs`).
fn definitions(value: &Value) -> Map<String, Value> {
    value
        .get("definitions")
        .or_else(|| value.get("$defs"))
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default()
}

/// Resolve `$ref`s and the non-null branch of `anyOf`/`oneOf`, so that
/// `Option<_>` fields resolve to the underlying object schema.
fn deref_schema<'a>(value: &'a Value, defs: &'a Map<String, Value>) -> &'a Value {
    let mut current = value;
    for _ in 0..8 {
        if let Some(reference) = current.get("$ref").and_then(Value::as_str) {
            let name = reference.rsplit('/').next().unwrap_or(reference);
            if let Some(resolved) = defs.get(name) {
                current = resolved;
                continue;
            }
        }
        if let Some(branches) = current
            .get("anyOf")
            .or_else(|| current.get("oneOf"))
            .and_then(Value::as_array)
        {
            let is_nullable = branches
                .iter()
                .any(|b| b.get("type").and_then(Value::as_str) == Some("null"));
            if is_nullable {
                if let Some(branch) = branches
                    .iter()
                    .find(|b| b.get("type").and_then(Value::as_str) != Some("null"))
                {
                    current = branch;
                    continue;
                }
            }
        }
        break;
    }
    current
}

fn render_example(out: &mut String, example: &str) {
    out.push_str("```toml\n");
    out.push_str(example.trim());
    out.push_str("\n```\n\n");
}

fn render_properties(
    out: &mut String,
    props: &Map<String, Value>,
    defs: &Map<String, Value>,
    level: usize,
) {
    for (name, raw) in props {
        let prop = deref_schema(raw, defs);
        out.push('\n');
        heading(out, level, name);

        if let Some(summary) = type_summary(prop, defs) {
            out.push_str("**Type:** ");
            out.push_str(&summary);
            out.push_str("\n\n");
        }
        let desc = raw
            .get("description")
            .or_else(|| prop.get("description"))
            .and_then(Value::as_str);
        if let Some(desc) = desc {
            out.push_str(desc);
            out.push_str("\n\n");
        }
        if let Some(example) = raw
            .get("x-lux-toml-example")
            .and_then(Value::as_str)
            .or_else(|| prop.get("x-lux-toml-example").and_then(Value::as_str))
        {
            render_example(out, example);
        }

        let resolved = deref_schema(prop, defs);
        if let Some(nested) = resolved.get("properties").and_then(Value::as_object) {
            render_properties(out, nested, defs, level + 1);
        } else if resolved.get("type").and_then(Value::as_str) == Some("array") {
            if let Some(items) = resolved.get("items") {
                let items = deref_schema(items, defs);
                if let Some(nested) = items.get("properties").and_then(Value::as_object) {
                    render_properties(out, nested, defs, level + 1);
                }
            }
        }
    }
}

fn heading(out: &mut String, level: usize, name: &str) {
    for _ in 0..level {
        out.push('#');
    }
    out.push(' ');
    out.push_str(name);
    out.push('\n');
}

/// A human-readable summary of a (sub)schema's type.
fn type_summary(value: &Value, defs: &Map<String, Value>) -> Option<String> {
    let value = deref_schema(value, defs);

    if let Some(values) = value.get("enum").and_then(Value::as_array) {
        let vals: Vec<String> = values
            .iter()
            .filter_map(Value::as_str)
            .map(|s| format!("\"{s}\""))
            .collect();
        if !vals.is_empty() {
            return Some(format!("one of {}", vals.join(", ")));
        }
    }

    if let Some(variants) = value.get("anyOf").or_else(|| value.get("oneOf")) {
        if let Some(variants) = variants.as_array() {
            let parts: Vec<String> = variants
                .iter()
                .filter_map(|v| type_summary(v, defs))
                .filter(|p| p != "null")
                .collect();
            if !parts.is_empty() {
                return Some(parts.join(" or "));
            }
        }
    }

    if let Some(items) = value.get("items") {
        if let Some(item) = type_summary(items, defs) {
            return Some(format!("array of {item}"));
        }
        return Some("array".to_string());
    }

    if let Some(additional) = value.get("additionalProperties") {
        if let Some(inner) = type_summary(additional, defs) {
            return Some(format!("map of `string` to {inner}"));
        }
    }

    match value.get("type") {
        Some(Value::String(t)) => Some((*t).clone()),
        Some(Value::Array(types)) => {
            let parts: Vec<String> = types
                .iter()
                .filter_map(Value::as_str)
                .filter(|t| *t != "null")
                .map(String::from)
                .collect();
            Some(parts.join(" or "))
        }
        _ => None,
    }
}

// Types describing the user-facing shape of fields whose serde
// representation differs from their Rust type,
// because they use custom `Deserialize` implementations.
//
// These exist only to feed `#[schemars(with = ...)]` annotations.

/// A single `[dependencies]`-style entry: either a bare version requirement
/// or a detailed table.
#[allow(dead_code)]
#[derive(JsonSchema)]
#[serde(untagged)]
pub(crate) enum DependencyEntry {
    /// A bare version requirement, e.g. ">= 1.0".
    Simple(String),
    /// A detailed dependency table.
    Detailed(DependencyTableEntry),
}

#[allow(dead_code)]
#[derive(JsonSchema)]
pub(crate) struct DependencyTableEntry {
    /// The version requirement, e.g. "1.0".
    /// Supports the same operators as `dependencies`.
    pub version: String,
    /// Whether the dependency is optional. Default: `false`.
    pub opt: Option<bool>,
    /// Whether the dependency should be pinned. Default: `false`.
    pub pin: Option<bool>,
    /// A git source. Supported shorthands: "github:owner/repo" (default if the
    /// prefix is omitted), "gitlab:owner/repo", "codeberg:owner/repo", and
    /// "sourcehut:owner/repo". Full HTTPS and SSH URLs are also accepted.
    /// If `rev` is unset, `version` is used as the commit SHA or tag.
    /// Git dependencies cannot be published to LuaRocks.
    pub git: Option<String>,
    /// A local path dependency.
    pub path: Option<String>,
    /// A commit SHA or tag to check out, separate from `version`.
    pub rev: Option<String>,
}

/// Overrides for one platform identifier.
///
/// Fields omitted from an override inherit the corresponding top-level field.
/// Dependency entries add to or replace top-level entries with the same name.
#[allow(dead_code)]
#[derive(JsonSchema)]
pub(crate) struct PlatformOverrides {
    /// Source retrieval overrides. Omitted fields inherit the top-level `source` template.
    pub source: Option<rockspec::toml::RockSourceTemplate>,
    /// Runtime Lua dependencies.
    pub dependencies: Option<std::collections::BTreeMap<String, DependencyEntry>>,
    /// Build-time Lua dependencies.
    pub build_dependencies: Option<std::collections::BTreeMap<String, DependencyEntry>>,
    /// System dependencies keyed by name.
    pub external_dependencies:
        Option<std::collections::BTreeMap<String, rockspec::external_dependency::Spec>>,
    /// Test-time Lua dependencies.
    pub test_dependencies: Option<std::collections::BTreeMap<String, DependencyEntry>>,
    /// Build specification overrides.
    pub build: Option<rockspec::build::internal::Spec>,
    /// Test specification overrides.
    pub test: Option<rockspec::test::internal::Spec>,
    /// Deployment option overrides.
    pub deploy: Option<rockspec::deploy::Spec>,
}

/// A `build.modules` entry: a source path, a list of source paths, or a
/// table describing a compiled module.
#[allow(dead_code)]
#[derive(JsonSchema)]
#[serde(untagged)]
pub(crate) enum ModuleSpec {
    /// A path to a Lua or C source file.
    SourcePath(String),
    /// A list of C source files.
    SourcePaths(Vec<String>),
    /// A table describing a compiled module.
    ModulePaths(ModulePathsSpec),
}

#[allow(dead_code)]
#[derive(JsonSchema)]
pub(crate) struct ModulePathsSpec {
    /// Path names of C sources.
    pub sources: Vec<String>,
    /// External libraries to link.
    pub libraries: Vec<String>,
    /// C defines, e.g. "FOO=bar".
    pub defines: Vec<String>,
    /// Directories for header lookup.
    pub incdirs: Vec<String>,
    /// Directories for library lookup.
    pub libdirs: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(JsonSchema)]
    #[allow(dead_code)]
    struct Example {
        /// Example field.
        #[schemars(extend("x-lux-toml-example" = "foo = \"bar\""))]
        foo: String,
    }

    #[test]
    fn renders_toml_examples() {
        let schema = schema_for!(Example);
        let markdown = to_markdown(&schema);
        let json = serde_json::to_string_pretty(&schema).unwrap();
        assert!(
            markdown.contains("```toml\nfoo = \"bar\"\n```"),
            "missing example in markdown:\n{markdown}\nschema:\n{json}"
        );
    }
}
