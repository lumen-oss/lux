use crate::package;
use crate::project::{Project, TOML_FILE_NAME};
use crate::rockspec::{source, toml, Rockspec};

use toml::{Error, Partial, Remote};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Generated {
    pub package: package::Name,
    pub version: package::Version,
    pub file_name: String,
    pub content: String,
}

#[derive(Clone, Debug, Default)]
pub struct Options {
    pub version: Option<package::Version>,
    pub source: Option<source::Remote>,
    pub project_root: Option<std::path::PathBuf>,
}

impl Generated {
    pub fn from_lux_toml(content: &str, options: Options) -> Result<Self, Error> {
        let partial = Partial::new_detached(TOML_FILE_NAME, content, Default::default())?;
        let Options {
            version,
            source,
            project_root,
        } = options;

        let version = version
            .or_else(|| partial.version_template.explicit_version())
            .ok_or(Error::MissingVersion)?;

        let remote = match source {
            Some(source) => {
                if matches!(&source.source_spec, source::Spec::File(_)) {
                    return Err(Error::GenerateSource(
                        toml::GenerateSourceError::UnsupportedFileSource,
                    ));
                }
                if matches!(&source.source_spec, source::Spec::Wally(_)) {
                    return Err(Error::UnsupportedSource(
                        "Wally sources are not supported in Lua rockspecs".to_string(),
                    ));
                }
                partial.to_detached_remote_with_explicit_source(version, source)?
            }
            None => partial.to_detached_remote_with_static_sources(version)?,
        };
        let content = match project_root.as_deref() {
            Some(root) => remote.to_lua_rockspec_string_with_root(root)?,
            None => remote.to_lua_rockspec_string_without_autodetection()?,
        };
        Ok(generated_rockspec(&remote, content))
    }

    pub fn from_project(project: &Project, options: Options) -> Result<Self, Error> {
        let partial = project.toml();
        let Options {
            version,
            source,
            project_root,
        } = options;

        let remote = match source {
            Some(source) => {
                let version = match version {
                    Some(version) => version,
                    None => partial.version()?,
                };
                partial.to_remote_with_explicit_source(version, source)?
            }
            None => partial.into_remote_with_version(version, None)?,
        };

        let autodetect_root = project_root.as_deref().unwrap_or(partial.lux_toml_dir());
        let content = remote.to_lua_rockspec_string_with_root(autodetect_root)?;
        Ok(generated_rockspec(&remote, content))
    }
}

fn generated_rockspec(remote: &Remote, content: String) -> Generated {
    let package = remote.package().clone();
    let version = remote.version().clone();
    let file_name = format!("{package}-{version}.rockspec");
    Generated {
        package,
        version,
        file_name,
        content,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rockspec;
    use std::path::PathBuf;

    const MANIFEST: &str = r#"
package = "foo"
version = "1.0.0"
lua = ">=5.1"

[source]
url = "https://example.com/$(PACKAGE)/$(PACKAGE)-$(VERSION).tar.gz"

[build]
type = "builtin"
"#;

    #[test]
    fn generates_rockspec_from_manifest() {
        let generated = Generated::from_lux_toml(MANIFEST, Default::default()).unwrap();

        assert_eq!(generated.package.to_string(), "foo");
        assert_eq!(generated.version.to_string(), "1.0.0-1");
        assert_eq!(generated.file_name, "foo-1.0.0-1.rockspec");
        assert!(generated
            .content
            .contains("https://example.com/foo/foo-1.0.0.tar.gz"));
        assert!(generated.content.contains("type = \"builtin\""));
    }

    #[test]
    fn applies_version_override() {
        let generated = Generated::from_lux_toml(
            MANIFEST,
            Options {
                version: Some(package::Version::parse("2.0.0").unwrap()),
                ..Default::default()
            },
        )
        .unwrap();

        assert_eq!(generated.version.to_string(), "2.0.0-1");
        assert_eq!(generated.file_name, "foo-2.0.0-1.rockspec");
        assert!(generated
            .content
            .contains("https://example.com/foo/foo-2.0.0.tar.gz"));
    }

    #[test]
    fn applies_source_override() {
        let manifest = r#"
package = "foo"
version = "1.0.0"
lua = ">=5.1"

[source]
url = "https://example.com/$(REF).tar.gz"

[build]
type = "builtin"
"#;
        let generated = Generated::from_lux_toml(
            manifest,
            Options {
                source: Some(source::Remote::new(
                    source::Local {
                        archive_name: Some(PathBuf::from("foo-1.0.0.tar.gz")),
                        unpack_dir: Some(PathBuf::from("foo-1.0.0")),
                    },
                    "https://cdn.example/foo-1.0.0.tar.gz".parse().unwrap(),
                )),
                ..Default::default()
            },
        )
        .unwrap();

        assert!(generated
            .content
            .contains("https://cdn.example/foo-1.0.0.tar.gz"));
        assert!(generated.content.contains("foo-1.0.0.tar.gz"));
        assert!(!generated.content.contains("$(REF)"));
    }

    #[test]
    fn reports_missing_version() {
        let manifest = r#"
package = "foo"
lua = ">=5.1"

[source]
url = "https://example.com/foo.tar.gz"

[build]
type = "builtin"
"#;
        let error = Generated::from_lux_toml(manifest, Default::default()).unwrap_err();
        assert!(matches!(error, Error::MissingVersion));
    }

    #[test]
    fn rejects_unresolved_source_placeholders() {
        let manifest = r#"
package = "foo"
version = "1.0.0"
lua = ">=5.1"

[source]
url = "https://example.com/$(REF).tar.gz"

[build]
type = "builtin"
"#;
        let error = Generated::from_lux_toml(manifest, Default::default()).unwrap_err();
        assert!(matches!(
            error,
            Error::GenerateSource(toml::GenerateSourceError::VariableSubstitution(_))
        ));
    }

    #[test]
    fn rejects_file_source_without_project_context() {
        let manifest = r#"
package = "foo"
version = "1.0.0"
lua = ">=5.1"

[source]
url = "file:///tmp/foo-1.0.0.tar.gz"

[build]
type = "builtin"
"#;
        let error = Generated::from_lux_toml(manifest, Default::default()).unwrap_err();
        assert!(matches!(
            error,
            Error::GenerateSource(toml::GenerateSourceError::UnsupportedFileSource)
        ));
    }

    #[test]
    fn autodetects_modules_only_with_project_root_option() {
        let temp_dir = assert_fs::TempDir::new().unwrap();
        std::fs::create_dir_all(temp_dir.path().join("src")).unwrap();
        std::fs::write(temp_dir.path().join("src/auto.luau"), "").unwrap();

        let generated = Generated::from_lux_toml(
            MANIFEST,
            Options {
                project_root: Some(temp_dir.path().to_path_buf()),
                ..Default::default()
            },
        )
        .unwrap();

        assert!(generated.content.contains("src/auto.luau"));
    }

    #[test]
    fn generates_from_existing_project() {
        let temp_dir = assert_fs::TempDir::new().unwrap();
        std::fs::write(temp_dir.path().join("lux.toml"), MANIFEST).unwrap();
        std::fs::create_dir_all(temp_dir.path().join("src")).unwrap();
        std::fs::write(temp_dir.path().join("src/auto.luau"), "").unwrap();
        let project = Project::from_exact(temp_dir.path()).unwrap().unwrap();

        let generated = Generated::from_project(&project, Default::default()).unwrap();

        assert_eq!(generated.file_name, "foo-1.0.0-1.rockspec");
        assert!(generated.content.contains("src/auto.luau"));
    }

    #[test]
    fn generates_platform_overrides() {
        let manifest = r#"
package = "foo"
version = "1.0.0"
lua = ">=5.1"

[source]
url = "https://example.com/foo-1.0.0.tar.gz"

[dependencies]
base = "1.0"

[build]
type = "builtin"

[platforms.linux.dependencies]
linux-dep = "1.0"

[platforms.linux.source]
url = "https://example.com/foo-1.0.0-linux.tar.gz"

[platforms.linux.build.modules]
native = "native.c"

[platforms.linux.external_dependencies.BAR]
library = "bar.so"

[platforms.windows.dependencies]
win-dep = "1.0"

[platforms.windows.source]
url = "https://example.com/foo-1.0.0-windows.tar.gz"
"#;
        let generated = Generated::from_lux_toml(manifest, Default::default()).unwrap();
        let rockspec = rockspec::lua::Remote::new(&generated.content).unwrap();

        let names = |deps: &Vec<rockspec::lua_dependency::Spec>| {
            deps.iter()
                .map(|dep| dep.name().to_string())
                .collect::<Vec<_>>()
        };
        let linux_deps = names(
            rockspec
                .dependencies()
                .get(&rockspec::platform::Identifier::Linux),
        );
        assert!(linux_deps.contains(&"base".to_string()));
        assert!(linux_deps.contains(&"linux-dep".to_string()));
        assert!(!linux_deps.contains(&"win-dep".to_string()));

        let windows_deps = names(
            rockspec
                .dependencies()
                .get(&rockspec::platform::Identifier::Windows),
        );
        assert!(windows_deps.contains(&"base".to_string()));
        assert!(windows_deps.contains(&"win-dep".to_string()));

        let linux_build = rockspec.build().get(&rockspec::platform::Identifier::Linux);
        let Some(rockspec::build::backend::Spec::Builtin(builtin)) = &linux_build.backend else {
            panic!("expected builtin backend");
        };
        let native: rockspec::build::backend::Module = "native".parse().unwrap();
        assert!(builtin.modules.contains_key(&native));

        assert!(rockspec
            .external_dependencies()
            .get(&rockspec::platform::Identifier::Linux)
            .contains_key("BAR"));

        let linux_source = rockspec
            .source()
            .get(&rockspec::platform::Identifier::Linux);
        assert!(matches!(
            &linux_source.source_spec,
            rockspec::source::Spec::Url(url)
                if url.as_str() == "https://example.com/foo-1.0.0-linux.tar.gz"
        ));
        let windows_source = rockspec
            .source()
            .get(&rockspec::platform::Identifier::Windows);
        assert!(matches!(
            &windows_source.source_spec,
            rockspec::source::Spec::Url(url)
                if url.as_str() == "https://example.com/foo-1.0.0-windows.tar.gz"
        ));
    }
}
