use lux_lib::package;
use lux_lib::rockspec::toml::{
    rockspec_from_lux_toml, rockspec_to_lux_toml, GenerateRockspecError, RockspecGenerationOptions,
    RockspecSource,
};
use lux_lib::rockspec::{platform::Identifier, Rockspec};

#[test]
fn converts_both_directions_through_public_api() {
    let rockspec = r#"
package = "foo"
version = "1.0.0-1"
source = { url = "https://example.com/foo-1.0.0.tar.gz" }
dependencies = {
    "bar >= 1.0",
    platforms = {
        windows = { "win-dep 1.0" },
    },
}
build = { type = "builtin" }
"#;
    let manifest = rockspec_to_lux_toml(rockspec).unwrap();
    let generated = rockspec_from_lux_toml(&manifest, Default::default()).unwrap();

    assert_eq!(generated.package.to_string(), "foo");
    assert_eq!(generated.version.to_string(), "1.0.0-1");
    assert_eq!(generated.file_name, "foo-1.0.0-1.rockspec");
    assert!(generated.content.contains("package = \"foo\""));
    assert!(generated
        .content
        .contains("https://example.com/foo-1.0.0.tar.gz"));

    let rockspec = lux_lib::rockspec::lua::Remote::new(&generated.content).unwrap();
    assert!(rockspec
        .dependencies()
        .get(&Identifier::Windows)
        .iter()
        .any(|dep| dep.name().to_string() == "win-dep"));
}

#[test]
fn supports_public_overrides_and_error_matching() {
    let manifest = r#"
package = "foo"
version = "1.0.0"
lua = ">=5.1"

[source]
url = "https://example.com/$(REF).tar.gz"

[build]
type = "builtin"
"#;
    let generated = rockspec_from_lux_toml(
        manifest,
        RockspecGenerationOptions {
            version: Some(package::Version::parse("2.0.0").unwrap()),
            source: Some(RockspecSource {
                url: "https://cdn.example/foo-2.0.0.tar.gz".to_string(),
                file: Some("foo-2.0.0.tar.gz".into()),
                dir: Some("foo-2.0.0".into()),
                tag: None,
                branch: None,
            }),
            project_root: None,
        },
    )
    .unwrap();
    assert_eq!(generated.file_name, "foo-2.0.0-1.rockspec");
    assert!(generated
        .content
        .contains("https://cdn.example/foo-2.0.0.tar.gz"));

    let missing_version = r#"
package = "foo"
lua = ">=5.1"

[source]
url = "https://example.com/foo.tar.gz"

[build]
type = "builtin"
"#;
    let error =
        rockspec_from_lux_toml(missing_version, RockspecGenerationOptions::default()).unwrap_err();
    assert!(matches!(error, GenerateRockspecError::MissingVersion));
}
