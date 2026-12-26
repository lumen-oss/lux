use std::path::PathBuf;

use miette::Diagnostic;
use thiserror::Error;

use crate::package;
use crate::project::{Project, TomlDeError, TOML_FILE_NAME};
use crate::rockspec::{self, source, Rockspec};

use super::{GenerateSourceError, GenerateVersionError, Partial, Remote};

#[derive(Debug, Error, Diagnostic)]
#[non_exhaustive]
pub enum GenerateRockspecError {
    #[error(transparent)]
    #[diagnostic(transparent)]
    InvalidToml(#[from] TomlDeError),
    #[error("cannot generate a rockspec without a version")]
    #[diagnostic(help("set `version` in lux.toml or pass an explicit version override"))]
    MissingVersion,
    #[error(transparent)]
    #[diagnostic(transparent)]
    Source(#[from] GenerateSourceError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Version(#[from] GenerateVersionError),
    #[error(transparent)]
    #[diagnostic(transparent)]
    InvalidProject(#[from] super::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    Rockspec(#[from] rockspec::Error),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratedRockspec {
    pub package: package::Name,
    pub version: package::Version,
    pub file_name: String,
    pub content: String,
}

#[derive(Clone, Debug)]
pub struct RockspecSource {
    pub url: String,
    pub file: Option<PathBuf>,
    pub dir: Option<PathBuf>,
    pub tag: Option<String>,
    pub branch: Option<String>,
}

impl RockspecSource {
    fn into_source_spec(self) -> source::internal::Spec {
        source::internal::Spec {
            url: Some(self.url),
            file: self.file,
            dir: self.dir,
            tag: self.tag,
            branch: self.branch,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct RockspecGenerationOptions {
    pub version: Option<package::Version>,
    pub source: Option<RockspecSource>,
    pub project_root: Option<PathBuf>,
}

pub fn rockspec_from_lux_toml(
    lux_toml_content: &str,
    options: RockspecGenerationOptions,
) -> Result<GeneratedRockspec, GenerateRockspecError> {
    let partial = Partial::new_detached(TOML_FILE_NAME, lux_toml_content, PathBuf::new())?;
    let RockspecGenerationOptions {
        version,
        source,
        project_root,
    } = options;

    let version = version
        .or_else(|| partial.version_template.explicit_version())
        .ok_or(GenerateRockspecError::MissingVersion)?;

    let source_block = match source {
        Some(source) => {
            if source.url.starts_with("file://") {
                return Err(GenerateRockspecError::Source(
                    GenerateSourceError::UnsupportedFileSource,
                ));
            }
            source.into_source_spec()
        }
        None => partial
            .source_template
            .try_generate_static(&partial.package, &version)?,
    };

    let remote = partial.to_detached_remote_with_explicit_source(version, source_block)?;
    let content = remote.to_lua_rockspec_string_with_root(project_root.as_deref())?;
    Ok(generated_rockspec(&remote, content))
}

pub fn rockspec_from_project(
    project: &Project,
    options: RockspecGenerationOptions,
) -> Result<GeneratedRockspec, GenerateRockspecError> {
    let partial = project.toml();
    let RockspecGenerationOptions {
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
            partial.to_remote_with_explicit_source(version, source.into_source_spec())?
        }
        None => partial.into_remote_with_version(version, None)?,
    };

    let autodetect_root = project_root
        .as_deref()
        .unwrap_or(partial.lux_toml_dir.as_path());
    let content = remote.to_lua_rockspec_string_with_root(Some(autodetect_root))?;
    Ok(generated_rockspec(&remote, content))
}

fn generated_rockspec(remote: &Remote, content: String) -> GeneratedRockspec {
    let package = remote.package().clone();
    let version = remote.version().clone();
    let file_name = format!("{package}-{version}.rockspec");
    GeneratedRockspec {
        package,
        version,
        file_name,
        content,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        let generated =
            rockspec_from_lux_toml(MANIFEST, RockspecGenerationOptions::default()).unwrap();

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
        let generated = rockspec_from_lux_toml(
            MANIFEST,
            RockspecGenerationOptions {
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
        let generated = rockspec_from_lux_toml(
            manifest,
            RockspecGenerationOptions {
                source: Some(RockspecSource {
                    url: "https://cdn.example/foo-1.0.0.tar.gz".to_string(),
                    file: Some(PathBuf::from("foo-1.0.0.tar.gz")),
                    dir: Some(PathBuf::from("foo-1.0.0")),
                    tag: None,
                    branch: None,
                }),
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
        let error = rockspec_from_lux_toml(manifest, Default::default()).unwrap_err();
        assert!(matches!(error, GenerateRockspecError::MissingVersion));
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
        let error = rockspec_from_lux_toml(manifest, Default::default()).unwrap_err();
        assert!(matches!(
            error,
            GenerateRockspecError::Source(GenerateSourceError::VariableSubstitution(_))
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
        let error = rockspec_from_lux_toml(manifest, Default::default()).unwrap_err();
        assert!(matches!(
            error,
            GenerateRockspecError::Source(GenerateSourceError::UnsupportedFileSource)
        ));
    }

    #[test]
    fn autodetects_modules_only_with_project_root_option() {
        let temp_dir = assert_fs::TempDir::new().unwrap();
        std::fs::create_dir_all(temp_dir.path().join("src")).unwrap();
        std::fs::write(temp_dir.path().join("src/auto.luau"), "").unwrap();

        let generated = rockspec_from_lux_toml(
            MANIFEST,
            RockspecGenerationOptions {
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

        let generated =
            rockspec_from_project(&project, RockspecGenerationOptions::default()).unwrap();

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

[platforms.linux.build.modules]
native = "native.c"

[platforms.linux.external_dependencies.BAR]
library = "bar.so"

[platforms.windows.dependencies]
win-dep = "1.0"
"#;
        let generated =
            rockspec_from_lux_toml(manifest, RockspecGenerationOptions::default()).unwrap();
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
    }
}
