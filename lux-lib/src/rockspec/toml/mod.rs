//! Structs and utilities for `lux.toml`

use miette::Diagnostic;

use crate::package;
use crate::project::TomlDeError;
use crate::rockspec;
use crate::ROCKSPEC_FUEL_LIMIT;
use thiserror::Error;

mod gen;
mod local;
pub(crate) mod lua_dependency;
mod partial;
mod remote;
mod render;
mod validate;

pub(crate) use self::gen::RockSourceTemplate;
pub use self::gen::{GenerateSourceError, GenerateVersionError};
pub use local::Local;
pub use partial::{Partial, RunSpec};
pub use remote::Remote;

#[derive(Debug, Error, Diagnostic)]
#[non_exhaustive]
pub enum Error {
    #[error(transparent)]
    #[diagnostic(transparent)]
    Toml(#[from] TomlDeError),
    #[error("cannot generate a rockspec without a version")]
    #[diagnostic(help("set `version` in lux.toml or pass an explicit version override"))]
    MissingVersion,
    #[error("rockspec field `{field}` cannot be imported")]
    #[diagnostic(help("{reason}"))]
    UnsupportedField { field: String, reason: String },
    #[error("could not serialize lux.toml: {0}")]
    Serialize(String),
    #[error("unsupported source: {0}")]
    UnsupportedSource(String),
    #[error("error generating rockspec source")]
    #[diagnostic(forward(0))]
    GenerateSource(#[from] GenerateSourceError),
    #[error("error generating rockspec version")]
    #[diagnostic(forward(0))]
    GenerateVersion(#[from] GenerateVersionError),
    #[error("generated rockspec exceeds computational limit of {ROCKSPEC_FUEL_LIMIT} steps")]
    #[diagnostic(help(
        r#"the rockspec may be too complex or contain too many dependencies.
        Try reducing the number of dependencies or simplifying build instructions."#
    ))]
    FuelLimitExceeded,
    #[error(
        r#"generated invalid Lua from TOML:
{0}
"#
    )]
    #[diagnostic(help("this is a bug in Lux. please report it."))]
    GeneratedInvalidLua(String),
    #[error("no lua version provided")]
    #[diagnostic(help(
        r#"add a `lua` field to your lux.toml, for example:

  lua = ">=5.1""#
    ))]
    NoLuaVersion,
    #[error("could not decode the test spec")]
    #[diagnostic(forward(0))]
    Decode(#[from] rockspec::test::DecodeError),
    #[error("could not decode the build spec")]
    #[diagnostic(forward(0))]
    Build(#[from] rockspec::build::internal::Error),
    #[error(transparent)]
    #[diagnostic(transparent)]
    PlatformValidation(#[from] rockspec::platform::Error),
    #[error("{}copy_directories cannot contain a rockspec name", ._0.as_ref().map(|p| format!("{p}: ")).unwrap_or_default())]
    CopyDirectoriesContainRockspecName(Option<String>),
    #[error("invalid `build.install.lib` key '{0}'")]
    #[diagnostic(help(r#"use a Lua module name (e.g. "foo.bar")"#))]
    InvalidInstallLibKey(String),
    #[error("could not decode the source spec")]
    #[diagnostic(forward(0))]
    RockSource(#[from] rockspec::source::Error),
    #[error("duplicate dependencies: {0}")]
    #[diagnostic(help("remove the duplicate entries from the [dependencies] table."))]
    DuplicateDependencies(package::List),
    #[error("duplicate test dependencies: {0}")]
    #[diagnostic(help("remove the duplicate entries from the [test_dependencies] table."))]
    DuplicateTestDependencies(package::List),
    #[error("duplicate build dependencies: {0}")]
    #[diagnostic(help("remove the duplicate entries from the [build_dependencies] table."))]
    DuplicateBuildDependencies(package::List),
    #[error(
        r#"dependencies field cannot contain 'lua'.
        Please provide the version in the top-level 'lua' field

        Example:

        ```toml
        package = "my-package"
        lua = ">=5.1"

        [dependencies]
        # do not add Lua here!
        ```
        "#
    )]
    DependenciesContainLua,
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use crate::rockspec;

    use assert_fs::prelude::{PathChild, PathCopy, PathCreateDir};
    use git2::Repository;
    use url::Url;

    use crate::{
        git::{self},
        project::{Project, TOML_FILE_NAME},
        rockspec::Rockspec,
    };

    use super::Partial;
    use proptest::prelude::*;

    #[test]
    fn project_toml_parsing() {
        let project_toml = r#"
        package = "my-package"
        version = "1.0.0"
        lua = "5.3"

        rockspec_format = "1.0"

        [source]
        url = "https://example.com"

        [dependencies]
        foo = "1.0"
        bar = ">=2.0"

        [run]
        args = ["--foo", "--bar"]

        [build]
        type = "builtin"
        "#;

        let project = Partial::new(TOML_FILE_NAME, project_toml, PathBuf::default()).unwrap();
        let _ = project.into_remote(None).unwrap();

        let project_toml = r#"
        package = "my-package"
        version = "1.0.0"
        lua = "5.1"

        [description]
        summary = "A summary"
        detailed = "A detailed description"
        license = "MIT"
        homepage = "https://example.com"
        issues_url = "https://example.com/issues"
        maintainer = "John Doe"
        labels = ["label1", "label2"]

        [supported_platforms]
        linux = true
        windows = false

        [dependencies]
        foo = "1.0"
        bar = ">=2.0"

        [build_dependencies]
        baz = "1.0"

        [external_dependencies.foo]
        header = "foo.h"

        [external_dependencies.bar]
        library = "libbar.so"

        [test_dependencies]
        busted = "69.420"

        [source]
        url = "https://example.com"
        hash = "sha256-di00mD8txN7rjaVpvxzNbnQsAh6H16zUtJZapH7U4HU="
        file = "my-package-1.0.0.tar.gz"
        dir = "my-package-1.0.0"

        [test]
        type = "command"
        script = "test.lua"
        flags = [ "foo", "bar" ]

        [run]
        command = "my-command"
        args = ["--foo", "--bar"]

        [build]
        type = "builtin"
        "#;

        let project = Partial::new(TOML_FILE_NAME, project_toml, PathBuf::default()).unwrap();
        let _ = project.into_remote(None).unwrap();
    }

    #[test]
    fn compare_project_toml_with_rockspec() {
        let project_toml = r#"
        package = "my-package"
        version = "1.0.0"
        lua = "5.1"

        # For testing, specify a custom rockspec format
        # (defaults to 3.0)
        rockspec_format = "1.0"

        [description]
        summary = "A summary"
        detailed = "A detailed description"
        license = "MIT"
        homepage = "https://example.com"
        issues_url = "https://example.com/issues"
        maintainer = "John Doe"
        labels = ["label1", "label2"]

        [supported_platforms]
        linux = true
        windows = false

        [dependencies]
        foo = "1.0"
        bar = ">=2.0"

        [build_dependencies]
        baz = "1.0"

        [external_dependencies.foo]
        header = "foo.h"

        [external_dependencies.bar]
        library = "libbar.so"

        [test_dependencies]
        busted = "1.0"

        [source]
        url = "https://example.com"
        file = "my-package-1.0.0.tar.gz"
        dir = "my-package-1.0.0"

        [test]
        type = "command"
        script = "test.lua"
        flags = [ "foo", "bar" ]

        [run]
        command = "my-command"
        args = ["--foo", "--bar"]

        [deploy]
        wrap_bin_scripts = false

        [build]
        type = "builtin"

        [build.install.lua]
        "foo.bar" = "src/bar.lua"

        [build.install.lib]
        "foo.baz" = "src/baz.c"

        [build.install.bin]
        "bla" = "src/bla"

        [build.install.conf]
        "cfg.conf" = "resources/config.conf"
        "#;

        let expected_rockspec = r#"
            rockspec_format = "1.0"
            package = "my-package"
            version = "1.0.0"

            source = {
                url = "https://example.com",
                file = "my-package-1.0.0.tar.gz",
                dir = "my-package-1.0.0",
            }

            description = {
                summary = "A summary",
                detailed = "A detailed description",
                license = "MIT",
                homepage = "https://example.com",
                issues_url = "https://example.com/issues",
                maintainer = "John Doe",
                labels = {"label1", "label2"},
            }

            supported_platforms = {"linux", "!windows"}

            dependencies = {
                "lua ==5.1",
                "foo ==1.0",
                "bar >=2.0",
            }

            build_dependencies = {
                "baz ==1.0",
            }

            external_dependencies = {
                foo = { header = "foo.h" },
                bar = { library = "libbar.so" },
            }

            source = {
                url = "https://example.com",
                hash = "sha256-di00mD8txN7rjaVpvxzNbnQsAh6H16zUtJZapH7U4HU=",
                file = "my-package-1.0.0.tar.gz",
                dir = "my-package-1.0.0",
            }

            test = {
                type = "command",
                script = "test.lua",
                flags = {"foo", "bar"},
            }

            deploy = {
                wrap_bin_scripts = false,
            }

            build = {
                type = "builtin",
                install = {
                    lua = {
                        ["foo.bar"] = "src/bar.lua",
                    },
                    lib = {
                        ["foo.baz"] = "src/baz.c",
                    },
                    bin = {
                        bla = "src/bla",
                    },
                    conf = {
                        ["cfg.conf"] = "resources/config.conf",
                    },
                },
            }
        "#;

        let expected_rockspec = rockspec::lua::Remote::new(expected_rockspec).unwrap();

        let project_toml = Partial::new(TOML_FILE_NAME, project_toml, PathBuf::default()).unwrap();
        let rockspec = project_toml
            .into_remote(None)
            .unwrap()
            .to_lua_rockspec()
            .unwrap();

        let sorted_package_reqs =
            |v: &rockspec::PerPlatform<Vec<rockspec::lua_dependency::Spec>>| {
                let mut v = v.current_platform().clone();
                v.sort_by(|a, b| a.name().cmp(b.name()));
                v
            };

        assert_eq!(rockspec.package(), expected_rockspec.package());
        assert_eq!(rockspec.version(), expected_rockspec.version());
        assert_eq!(rockspec.description(), expected_rockspec.description());
        assert_eq!(
            rockspec.supported_platforms(),
            expected_rockspec.supported_platforms()
        );
        assert_eq!(
            sorted_package_reqs(rockspec.dependencies()),
            sorted_package_reqs(expected_rockspec.dependencies())
        );
        assert_eq!(
            sorted_package_reqs(rockspec.build_dependencies()),
            sorted_package_reqs(expected_rockspec.build_dependencies())
        );
        assert_eq!(
            rockspec.external_dependencies(),
            expected_rockspec.external_dependencies()
        );
        assert_eq!(rockspec.source(), expected_rockspec.source());
        assert_eq!(rockspec.build(), expected_rockspec.build());
        assert_eq!(rockspec.format(), expected_rockspec.format());
    }

    #[test]
    fn merge_project_toml_with_partial_rockspec() {
        let project_toml = r#"
        package = "my-package"
        version = "1.0.0"
        lua = "5.1"

        # For testing, specify a custom rockspec format
        # (defaults to 3.0)
        rockspec_format = "1.0"

        [description]
        summary = "A summary"
        detailed = "A detailed description"
        license = "MIT"
        homepage = "https://example.com"
        issues_url = "https://example.com/issues"
        maintainer = "John Doe"
        labels = ["label1", "label2"]

        [supported_platforms]
        linux = true
        windows = false

        [dependencies]
        foo = "1.0"
        bar = ">=2.0"

        [build_dependencies]
        baz = "1.0"

        [external_dependencies.foo]
        header = "foo.h"

        [external_dependencies.bar]
        library = "libbar.so"

        [test_dependencies]
        busted = "1.0"

        [source]
        url = "https://example.com"
        file = "my-package-1.0.0.tar.gz"
        dir = "my-package-1.0.0"

        [test]
        type = "command"
        script = "test.lua"
        flags = [ "foo", "bar" ]

        [run]
        command = "my-command"
        args = [ "--foo", "--bar" ]

        [build]
        type = "builtin"
        "#;

        let mergable_rockspec_content = r#"
            rockspec_format = "1.0"
            package = "my-package-overwritten"

            description = {
                summary = "A summary overwritten",
                detailed = "A detailed description overwritten",
                license = "GPL-2.0",
                homepage = "https://example.com/overwritten",
                issues_url = "https://example.com/issues/overwritten",
                maintainer = "John Doe Overwritten",
                labels = {"over", "written"},
            }

            -- Inverted supported platforms
            supported_platforms = {"!linux", "windows"}

            dependencies = {
                "lua 5.1",
                "foo >1.0",
                "bar <=2.0",
            }

            build_dependencies = {
                "baz >1.0",
            }

            external_dependencies = {
                foo = { header = "overwritten.h" },
                bar = { library = "overwritten.so" },
            }

            test = {
                type = "command",
                script = "overwritten.lua",
                flags = {"over", "written"},
            }

            build = {
                type = "builtin",
            }
        "#;

        let remote_rockspec_content = format!(
            r#"{}
            version = "1.0.0"
            source = {{
                url = "https://example.com",
                file = "my-package-1.0.0.tar.gz",
                dir = "my-package-1.0.0",
            }}
        "#,
            mergable_rockspec_content
        );

        let project_toml = Partial::new(TOML_FILE_NAME, project_toml, PathBuf::default()).unwrap();
        let partial_rockspec = rockspec::lua::Partial::new(mergable_rockspec_content).unwrap();
        let expected_rockspec = rockspec::lua::Remote::new(&remote_rockspec_content).unwrap();

        let merged = project_toml
            .merge(partial_rockspec)
            .into_remote(None)
            .unwrap();

        let sorted_package_reqs =
            |v: &rockspec::PerPlatform<Vec<rockspec::lua_dependency::Spec>>| {
                let mut v = v.current_platform().clone();
                v.sort_by(|a, b| a.name().cmp(b.name()));
                v
            };

        assert_eq!(merged.package(), expected_rockspec.package());
        assert_eq!(merged.version(), expected_rockspec.version());
        assert_eq!(merged.description(), expected_rockspec.description());
        assert_eq!(
            merged.supported_platforms(),
            expected_rockspec.supported_platforms()
        );
        assert_eq!(
            sorted_package_reqs(merged.dependencies()),
            sorted_package_reqs(expected_rockspec.dependencies())
        );
        assert_eq!(
            sorted_package_reqs(merged.build_dependencies()),
            sorted_package_reqs(expected_rockspec.build_dependencies())
        );
        assert_eq!(
            merged.external_dependencies(),
            expected_rockspec.external_dependencies()
        );
        assert_eq!(merged.source(), expected_rockspec.source());
        assert_eq!(merged.build(), expected_rockspec.build());
        assert_eq!(merged.format(), expected_rockspec.format());
        // Ensure that the run command is retained after merge.
        assert!(merged.local.run().is_some());
    }

    #[test]
    fn wally_dependency_parsing() {
        let project_toml = r#"
        package = "my-package"
        version = "1.0.0"
        lua = "5.1"

        [dependencies.roact]
        wally = "jsdotperf/roact@^1.4.0"

        [build]
        type = "builtin"
        "#;

        let project = Partial::new(TOML_FILE_NAME, project_toml, PathBuf::default()).unwrap();
        let deps = project.dependencies.unwrap();
        assert_eq!(deps.len(), 1);
        assert_eq!(deps[0].name().to_string(), "roact");
        assert!(matches!(
            deps[0].source(),
            Some(rockspec::source::Spec::Wally(req)) if req.name().to_string() == "jsdotperf/roact"
        ));
    }

    #[test]
    fn wally_dependency_conflicts_with_version() {
        let project_toml = r#"
        package = "my-package"
        version = "1.0.0"
        lua = "5.1"

        [dependencies.roact]
        wally = "jsdotperf/roact@^1.4.0"
        version = "1.4.0"

        [build]
        type = "builtin"
        "#;

        Partial::new(TOML_FILE_NAME, project_toml, PathBuf::default()).unwrap_err();
    }

    #[test]
    fn project_toml_with_lua_in_dependencies() {
        let project_toml = r#"
        package = "my-package"
        version = "1.0.0"
        # lua = ">5.1"

        [dependencies]
        lua = "5.1" # disallowed

        [build]
        type = "builtin"
        "#;

        Partial::new(TOML_FILE_NAME, project_toml, PathBuf::default())
            .unwrap()
            .into_local()
            .unwrap_err();
    }

    fn validate_lib_key(key: &str) -> Result<(), super::Error> {
        let project_toml = format!(
            "package = \"my-package\"\nversion = \"1.0.0\"\nlua = \"5.1\"\n\n\
             [build.install.lib]\n'{key}' = \"lib/foo/bar.so\"\n"
        );
        Partial::new(TOML_FILE_NAME, &project_toml, PathBuf::default())
            .unwrap()
            .into_local()
            .map(|_| ())
    }

    proptest! {
        #[test]
        fn install_lib_keys_with_separators_are_rejected(
            left in "[a-zA-Z0-9_]{0,6}",
            separator in prop::sample::select(vec!['/', '\\']),
            right in "[a-zA-Z0-9_./]{0,6}",
        ) {
            let key = format!("{left}{separator}{right}");
            prop_assert!(matches!(
                validate_lib_key(&key),
                Err(super::Error::InvalidInstallLibKey(_))
            ));
        }

        #[test]
        fn install_lib_keys_with_empty_components_are_rejected(
            left in "[a-zA-Z0-9_]{0,6}",
            right in "[a-zA-Z0-9_]{0,6}",
        ) {
            let key = format!("{left}..{right}");
            prop_assert!(matches!(
                validate_lib_key(&key),
                Err(super::Error::InvalidInstallLibKey(_))
            ));
        }

        #[test]
        fn dotted_install_lib_keys_are_accepted(
            key in "[a-zA-Z0-9_]{1,6}([.][a-zA-Z0-9_]{1,6})*",
        ) {
            prop_assert!(validate_lib_key(&key).is_ok());
        }
    }

    #[test]
    fn project_toml_with_invalid_run_command() {
        for command in ["lua", "lua5.1", "lua5.2", "lua5.3", "lua5.4", "luajit"] {
            let project_toml = format!(
                r#"
                package = "my-package"
                version = "1.0.0"
                lua = "5.1"

                [build]
                type = "builtin"

                [run]
                command = "{command}"
                "#,
            );

            Partial::new(TOML_FILE_NAME, &project_toml, PathBuf::default()).unwrap_err();
        }
    }

    #[test]
    fn project_root_dir_override_and_rockspec_generation() {
        let project_toml = r#"
        package = "my-package"
        version = "1.0.0"
        lua = "5.1"

        [project]
        root_dir = ".."

        [source]
        url = "https://example.com"

        [build]
        type = "builtin"
        "#;

        let workspace_root = assert_fs::TempDir::new().unwrap();
        let lux_toml_dir = workspace_root.child("proj");
        lux_toml_dir.create_dir_all().unwrap();
        std::fs::write(lux_toml_dir.join(TOML_FILE_NAME), project_toml).unwrap();

        let project =
            Partial::new(TOML_FILE_NAME, project_toml, lux_toml_dir.to_path_buf()).unwrap();
        let local = project.into_local().unwrap();
        let rockspec::source::Spec::File(root_dir) = &local.source().current_platform().source_spec
        else {
            panic!("expected a file source");
        };
        assert_eq!(
            root_dir,
            &std::fs::canonicalize(workspace_root.path()).unwrap()
        );

        // The `[project]` table must be ignored when generating a rockspec.
        let rockspec = local.to_lua_rockspec().unwrap();
        assert!(!rockspec
            .to_lua_remote_rockspec_string()
            .unwrap()
            .contains("root_dir"));
    }

    #[test]
    fn generate_non_deterministic_git_source() {
        let rockspec_content = r#"
            package = "test-package"
            version = "1.0.0"
            lua = ">=5.1"

            [source]
            url = "git+https://exaple.com/repo.git"

            [build]
            type = "builtin"
        "#;

        Partial::new(TOML_FILE_NAME, rockspec_content, PathBuf::default())
            .unwrap()
            .into_remote(None)
            .unwrap_err();
    }

    #[test]
    fn generate_deterministic_git_source() {
        let rockspec_content = r#"
            package = "test-package"
            version = "1.0.0"
            lua = ">=5.1"

            [source]
            url = "git+https://exaple.com/owner/repo.git"
            tag = "v0.1.0"

            [build]
            type = "builtin"
        "#;

        Partial::new(TOML_FILE_NAME, rockspec_content, PathBuf::default())
            .unwrap()
            .into_remote(None)
            .unwrap();
    }

    #[test]
    fn generated_rockspec_format_follows_teal_build_dependency() {
        let rockspec = |build_dependencies: &str| {
            let content = format!(
                r#"
package = "test-package"
version = "1.0.0"
lua = ">=5.1"

[source]
url = "git+https://example.com/owner/repo.git"
tag = "v0.1.0"

[build]
type = "builtin"
{build_dependencies}
"#
            );
            Partial::new(TOML_FILE_NAME, &content, PathBuf::default())
                .unwrap()
                .into_remote(None)
                .unwrap()
                .to_lua_remote_rockspec_string()
                .unwrap()
        };
        assert!(rockspec("").contains("rockspec_format = \"3.1\""));
        assert!(
            rockspec("[build_dependencies]\ntl = \">=0.24\"").contains("rockspec_format = \"3.2\"")
        );
    }

    #[test]
    fn generate_git_source_with_branch() {
        let rockspec_content = r#"
            package = "test-package"
            version = "1.0.0"
            lua = ">=5.1"

            [source]
            url = "git+https://example.com/owner/repo.git"
            branch = "main"

            [build]
            type = "builtin"
        "#;

        let toml = Partial::new(TOML_FILE_NAME, rockspec_content, PathBuf::default())
            .unwrap()
            .into_remote(None)
            .unwrap();

        let lua = toml.to_lua_remote_rockspec_string().unwrap();
        assert!(lua.contains("branch = \"main\""));
        assert!(!lua.contains("tag = "));
    }

    fn init_git_repo(path: &std::path::Path) -> Repository {
        let repo = Repository::init(path).unwrap();
        {
            let tree_id = repo.index().unwrap().write_tree().unwrap();
            let tree = repo.find_tree(tree_id).unwrap();
            let sig = git2::Signature::now("name", "email").unwrap();
            repo.commit(Some("HEAD"), &sig, &sig, "initial", &tree, &[])
                .unwrap();
        }
        repo
    }

    fn init_sample_project_repo(temp_dir: &assert_fs::TempDir) -> Repository {
        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/sample-projects/source-template/");
        temp_dir.copy_from(&sample_project, &["**"]).unwrap();
        init_git_repo(temp_dir.path())
    }

    fn create_tag(repo: &Repository, name: &str) {
        let sig = git2::Signature::now("name", "email").unwrap();
        let id = repo.head().unwrap().target().unwrap();
        let obj = repo.find_object(id, None).unwrap();
        repo.tag(name, &obj, &sig, "msg", true).unwrap();
    }

    #[test]
    fn test_git_project_generate_dev_source() {
        let project_root = assert_fs::TempDir::new().unwrap();
        init_sample_project_repo(&project_root);
        let project = Project::from_exact(&project_root).unwrap().unwrap();
        let remote_project_toml = project.toml().into_remote(None).unwrap();
        let source = remote_project_toml.source.current_platform();
        let source_spec = &source.source_spec;
        assert!(matches!(source_spec, &rockspec::source::Spec::Git { .. }));
        if let rockspec::source::Spec::Git(git::Source { url, git_ref }) = source_spec {
            let expected_url: git::remote::Url =
                "https://github.com/lumen-oss/lux.git".parse().unwrap();
            assert_eq!(url, &expected_url);
            assert!(git_ref.is_some());
        }
        assert_eq!(source.fetch_unpack_dir(), Some("lux-dev".into()));
    }

    #[test]
    fn test_git_project_generate_non_semver_tag_source() {
        let project_root = assert_fs::TempDir::new().unwrap();
        let repo = init_sample_project_repo(&project_root);
        let tag_name = "bla";
        create_tag(&repo, tag_name);
        let project = Project::from_exact(&project_root).unwrap().unwrap();
        let remote_project_toml = project.toml().into_remote(None).unwrap();
        let source = remote_project_toml.source.current_platform();
        let source_spec = &source.source_spec;
        assert!(matches!(source_spec, &rockspec::source::Spec::Git { .. }));
        if let rockspec::source::Spec::Git(git::Source { url, git_ref }) = source_spec {
            let expected_url: git::remote::Url =
                "https://github.com/lumen-oss/lux.git".parse().unwrap();
            assert_eq!(url, &expected_url);
            assert_eq!(git_ref, &Some(git::Ref::Tag(tag_name.to_string())));
        }
        assert_eq!(source.fetch_unpack_dir(), Some("lux-dev".into()));
    }

    #[test]
    fn test_git_project_generate_release_source_tag_with_v_prefix() {
        let project_root = assert_fs::TempDir::new().unwrap();
        let repo = init_sample_project_repo(&project_root);
        let tag_name = "v1.0.0";
        create_tag(&repo, "bla");
        create_tag(&repo, tag_name);
        let project = Project::from_exact(&project_root).unwrap().unwrap();
        let remote_project_toml = project.toml().into_remote(None).unwrap();
        let source = remote_project_toml.source.current_platform();
        let source_spec = &source.source_spec;
        assert!(matches!(source_spec, &rockspec::source::Spec::Url { .. }));
        if let rockspec::source::Spec::Url(url) = source_spec {
            let expected_url: Url = "https://github.com/lumen-oss/lux/archive/refs/tags/v1.0.0.zip"
                .parse()
                .unwrap();
            assert_eq!(url, &expected_url);
        }
        assert_eq!(source.fetch_unpack_dir(), Some("lux-1.0.0".into()));
    }

    #[test]
    fn test_git_project_generate_release_source_tag_without_v_prefix() {
        let project_root = assert_fs::TempDir::new().unwrap();
        let repo = init_sample_project_repo(&project_root);
        create_tag(&repo, "bla");
        let tag_name = "1.0.0";
        create_tag(&repo, tag_name);
        let project = Project::from_exact(&project_root).unwrap().unwrap();
        let remote_project_toml = project.toml().into_remote(None).unwrap();
        let source = remote_project_toml.source.current_platform();
        let source_spec = &source.source_spec;
        assert!(matches!(source_spec, &rockspec::source::Spec::Url { .. }));
        if let rockspec::source::Spec::Url(url) = source_spec {
            let expected_url: Url = "https://github.com/lumen-oss/lux/archive/refs/tags/1.0.0.zip"
                .parse()
                .unwrap();
            assert_eq!(url, &expected_url);
        }
        assert_eq!(source.fetch_unpack_dir(), Some("lux-1.0.0".into()));
    }

    #[test]
    fn test_git_project_in_subdirectory() {
        let temp_dir = assert_fs::TempDir::new().unwrap();
        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/sample-projects/source-template/");
        let project_dir = temp_dir.child("lux");
        project_dir.create_dir_all().unwrap();
        project_dir.copy_from(&sample_project, &["**"]).unwrap();
        let repo = init_git_repo(temp_dir.path());
        create_tag(&repo, "bla");
        let tag_name = "1.0.0";
        create_tag(&repo, tag_name);
        let project = Project::from_exact(&project_dir).unwrap().unwrap();
        let remote_project_toml = project.toml().into_remote(None).unwrap();
        let source = remote_project_toml.source.current_platform();
        let source_spec = &source.source_spec;
        assert!(matches!(source_spec, &rockspec::source::Spec::Url { .. }));
        if let rockspec::source::Spec::Url(url) = source_spec {
            let expected_url: Url = "https://github.com/lumen-oss/lux/archive/refs/tags/1.0.0.zip"
                .parse()
                .unwrap();
            assert_eq!(url, &expected_url);
        }
        assert_eq!(source.fetch_unpack_dir(), Some("lux-1.0.0".into()));
    }

    #[test]
    fn test_git_project_in_subdirectory_generate_dev_source() {
        let temp_dir = assert_fs::TempDir::new().unwrap();
        let sample_project = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("resources/test/sample-projects/source-template/");
        let project_dir = temp_dir.child("lux");
        project_dir.create_dir_all().unwrap();
        project_dir.copy_from(&sample_project, &["**"]).unwrap();
        init_git_repo(temp_dir.path());

        let project = Project::from_exact(&project_dir).unwrap().unwrap();
        let remote_project_toml = project.toml().into_remote(None).unwrap();
        let rockspec::source::Spec::Git(git::Source { git_ref, .. }) =
            &remote_project_toml.source.current_platform().source_spec
        else {
            panic!("expected a git source");
        };
        assert!(git_ref.is_some());
    }

    fn plattest_module_paths(
        build: &rockspec::build::Spec,
    ) -> &rockspec::build::backend::ModulePaths {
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

    fn dependency_names(dependencies: &[rockspec::lua_dependency::Spec]) -> Vec<String> {
        dependencies
            .iter()
            .map(|dep| dep.name().to_string())
            .collect()
    }

    fn assert_effective_platform_overrides(rockspec: &impl Rockspec) {
        let unix_build = rockspec.build().get(&rockspec::platform::Identifier::Unix);
        let unix_paths = plattest_module_paths(unix_build);
        assert_eq!(unix_paths.sources, vec![PathBuf::from("src/plattest.c")]);
        assert_eq!(unix_paths.libraries, vec![PathBuf::from("m")]);

        let linux_paths =
            plattest_module_paths(rockspec.build().get(&rockspec::platform::Identifier::Linux));
        assert_eq!(linux_paths.sources, vec![PathBuf::from("src/plattest.c")]);
        assert_eq!(linux_paths.libraries, vec![PathBuf::from("m")]);

        let windows_paths = plattest_module_paths(
            rockspec
                .build()
                .get(&rockspec::platform::Identifier::Windows),
        );
        assert_eq!(windows_paths.sources, vec![PathBuf::from("src/plattest.c")]);
        assert!(windows_paths.libraries.is_empty());

        let unix_dependencies = dependency_names(
            rockspec
                .dependencies()
                .get(&rockspec::platform::Identifier::Unix),
        );
        assert!(unix_dependencies.contains(&"base-dep".to_string()));
        assert!(unix_dependencies.contains(&"unix-dep".to_string()));
        assert!(!unix_dependencies.contains(&"win-only".to_string()));

        let windows_dependencies = dependency_names(
            rockspec
                .dependencies()
                .get(&rockspec::platform::Identifier::Windows),
        );
        assert!(windows_dependencies.contains(&"base-dep".to_string()));
        assert!(windows_dependencies.contains(&"win-only".to_string()));
        assert!(!windows_dependencies.contains(&"unix-dep".to_string()));

        let unix_external = rockspec
            .external_dependencies()
            .get(&rockspec::platform::Identifier::Unix);
        assert!(unix_external.contains_key("FOO"));
        assert!(unix_external.contains_key("BAR"));

        let windows_external = rockspec
            .external_dependencies()
            .get(&rockspec::platform::Identifier::Windows);
        assert!(windows_external.contains_key("FOO"));
        assert!(!windows_external.contains_key("BAR"));
    }

    #[test]
    fn source_platform_overrides() {
        let project_toml = r#"
        package = "my-package"
        version = "1.0.0"
        lua = ">=5.1"

        [source]
        url = "git+https://example.com/$(PACKAGE).git"
        tag = "v1.0.0"
        file = "my-package-1.0.0.tar.gz"
        dir = "my-package-1.0.0"

        [platforms.windows.source]
        url = "git+https://example.com/windows/$(PACKAGE).git"

        [platforms.macosx.source]
        branch = "macos"

        [build]
        type = "builtin"
        "#;

        let remote = Partial::new(TOML_FILE_NAME, project_toml, PathBuf::default())
            .unwrap()
            .into_remote(None)
            .unwrap();

        let base_url: git::remote::Url = "https://example.com/my-package.git".parse().unwrap();
        let windows_url: git::remote::Url = "https://example.com/windows/my-package.git"
            .parse()
            .unwrap();

        let linux = remote.source().get(&rockspec::platform::Identifier::Linux);
        assert_eq!(
            linux.source_spec,
            rockspec::source::Spec::Git(git::Source {
                url: base_url.clone(),
                git_ref: Some(git::Ref::Tag("v1.0.0".into())),
            })
        );
        assert_eq!(linux.archive_name, Some("my-package-1.0.0.tar.gz".into()));
        assert_eq!(linux.unpack_dir, Some("my-package-1.0.0".into()));

        let windows = remote
            .source()
            .get(&rockspec::platform::Identifier::Windows);
        assert_eq!(
            windows.source_spec,
            rockspec::source::Spec::Git(git::Source {
                url: windows_url,
                git_ref: Some(git::Ref::Tag("v1.0.0".into())),
            })
        );
        assert_eq!(windows.archive_name, Some("my-package-1.0.0.tar.gz".into()));
        assert_eq!(windows.unpack_dir, Some("my-package-1.0.0".into()));

        let macosx = remote.source().get(&rockspec::platform::Identifier::MacOSX);
        assert_eq!(
            macosx.source_spec,
            rockspec::source::Spec::Git(git::Source {
                url: base_url,
                git_ref: Some(git::Ref::Branch("macos".into())),
            })
        );
        assert_eq!(macosx.archive_name, Some("my-package-1.0.0.tar.gz".into()));
        assert_eq!(macosx.unpack_dir, Some("my-package-1.0.0".into()));

        let lua = remote.to_lua_remote_rockspec_string().unwrap();
        assert!(lua.contains("platforms = {"));
        assert!(lua.contains("windows = {"));
        assert!(lua.contains("https://example.com/windows/my-package.git"));

        let reparsed = rockspec::lua::Remote::new(&lua).unwrap();
        for identifier in [
            rockspec::platform::Identifier::Linux,
            rockspec::platform::Identifier::Windows,
            rockspec::platform::Identifier::MacOSX,
        ] {
            assert_eq!(
                reparsed.source().get(&identifier),
                remote.source().get(&identifier)
            );
        }
    }

    #[test]
    fn merge_and_render_platform_overrides() {
        let project_toml = r#"
        package = "my-package"
        version = "1.0.0"
        lua = ">=5.1"

        [source]
        url = "https://example.com"

        [dependencies]
        base-dep = "1.0"

        [external_dependencies.FOO]
        header = "foo.h"

        [build]
        type = "builtin"

        [build.modules.plattest]
        sources = ["src/plattest.c"]

        [platforms.windows.dependencies]
        win-only = "1.0"

        [platforms.unix.external_dependencies.BAR]
        library = "libbar.so"
        "#;
        let extra_rockspec = r#"
            package = "my-package"

            dependencies = {
                platforms = {
                    unix = { "unix-dep 1.0" },
                },
            }

            build = {
                modules = {
                    plattest = { sources = { "src/plattest.c" } },
                },
                platforms = {
                    unix = {
                        modules = {
                            plattest = { libraries = { "m" } },
                        },
                    },
                },
            }
        "#;

        let project_toml = Partial::new(TOML_FILE_NAME, project_toml, PathBuf::default()).unwrap();
        let partial_rockspec = rockspec::lua::Partial::new(extra_rockspec).unwrap();
        let local = project_toml.merge(partial_rockspec).into_local().unwrap();

        assert_effective_platform_overrides(&local);

        let lua = local.to_lua_remote_rockspec_string().unwrap();
        let reparsed = rockspec::lua::Remote::new(&lua).unwrap();
        assert_effective_platform_overrides(&reparsed);
    }
}
