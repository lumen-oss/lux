use lux_lib::package;
use lux_lib::rockspec::lua::{self, Remote};
use lux_lib::rockspec::source;
use lux_lib::rockspec::toml::Error;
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
    let manifest = Remote::new(rockspec).unwrap().to_lux_toml().unwrap();
    let generated = lua::Generated::from_lux_toml(&manifest, Default::default()).unwrap();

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
    let generated = lua::Generated::from_lux_toml(
        manifest,
        lua::generate::Options {
            version: Some(package::Version::parse("2.0.0").unwrap()),
            source: Some(source::Remote::new(
                source::Local {
                    archive_name: Some("foo-2.0.0.tar.gz".into()),
                    unpack_dir: Some("foo-2.0.0".into()),
                },
                "https://cdn.example/foo-2.0.0.tar.gz".parse().unwrap(),
            )),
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
    let error = lua::Generated::from_lux_toml(missing_version, lua::generate::Options::default())
        .unwrap_err();
    assert!(matches!(error, Error::MissingVersion));
}
