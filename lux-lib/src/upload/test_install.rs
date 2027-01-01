use bon::Builder;
use itertools::Itertools;
use miette::Diagnostic;
use thiserror::Error;

use crate::{
    build,
    config::Config,
    drivers::{InstallPackages, InstallPackagesError},
    fs,
    lockfile::LockedPackage,
    lua,
    operations::install,
    package::{self, db::PackageDB},
    pipeline::discover::FoundPackage,
    rockspec::{self, LuaVersionCompatibility, Rockspec},
    tree,
};

#[derive(Debug, Error, Diagnostic)]
#[error(transparent)]
#[non_exhaustive]
pub enum Error {
    #[diagnostic(transparent)]
    LuaVersion(#[from] lua::version::Error),
    #[diagnostic(transparent)]
    Rockspec(#[from] rockspec::Error),
    #[diagnostic(transparent)]
    PackageDB(#[from] package::db::Error),
    #[diagnostic(transparent)]
    Tree(#[from] tree::Error),
    #[diagnostic(transparent)]
    TempDir(#[from] fs::Error),
    #[diagnostic(transparent)]
    Install(#[from] Box<InstallPackagesError>),
}

impl From<InstallPackagesError> for Error {
    fn from(source: InstallPackagesError) -> Self {
        Self::Install(Box::new(source))
    }
}

/// Installs rockspecs into a temporary tree, to check that they can be installed
/// before uploading them.
///
/// The rockspecs are installed together, so they can depend on each other
/// even if none of them has been uploaded yet.
#[derive(Builder)]
#[builder(start_fn = new, finish_fn(name = _build, vis = ""))]
pub struct TestInstall<'a> {
    rockspecs: Vec<rockspec::lua::Remote>,
    config: &'a Config,
}

impl<State> TestInstallBuilder<'_, State>
where
    State: test_install_builder::State + test_install_builder::IsComplete,
{
    /// Returns the installed packages, including dependencies.
    /// The temporary tree has been deleted by the time this returns.
    pub async fn install(self) -> Result<Vec<LockedPackage>, Error> {
        let args = self._build();

        let temp_dir = fs::tempfile::tempdir()?;
        let config = args.config.clone().with_tree(temp_dir.path().to_path_buf());

        let lua_version = lua::Version::from(&config)?.clone();
        for rockspec in &args.rockspecs {
            rockspec.validate_lua_version(&lua_version)?;
        }
        let tree = config.user_tree(lua_version)?;

        let install_specs = args
            .rockspecs
            .iter()
            .map(|rockspec| {
                let package =
                    package::Spec::new(rockspec.package().clone(), rockspec.version().clone());
                install::Spec::new(package.into_package_req(), tree::EntryType::Entrypoint)
                    .build_behaviour(build::Behaviour::Force)
                    .build()
            })
            .collect_vec();
        let roots = args
            .rockspecs
            .into_iter()
            .map(FoundPackage::from_rockspec)
            .collect_vec();
        let package_db = PackageDB::from_config(&config).await?.with_local(roots);

        let (installed, _) = InstallPackages::new(&config, &tree)
            .package_db(package_db)
            .packages(install_specs)
            .install()
            .await?;
        Ok(installed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use assert_fs::{
        prelude::{PathChild, PathCreateDir},
        TempDir,
    };
    use httptest::{
        matchers::{matches, request},
        responders::status_code,
        Expectation, Server,
    };
    use url::Url;

    use crate::config;

    fn rockspec(package: &str, version: &str, dependencies: &str) -> rockspec::lua::Remote {
        rockspec::lua::Remote::new(&format!(
            r#"
            package = '{package}'
            version = '{version}'
            source = {{
                url = 'https://github.com/lumen-oss/luarocks-stub',
            }}
            dependencies = {{ {dependencies} }}
            "#
        ))
        .unwrap()
    }

    /// Sources come from a vendor directory and the server's manifest is empty,
    /// so these tests don't need a network connection.
    async fn test_install(
        user_tree: &TempDir,
        rockspecs: Vec<rockspec::lua::Remote>,
    ) -> Result<Vec<LockedPackage>, Error> {
        let server = Server::run();
        server.expect(
            Expectation::matching(request::path(matches(r"^/manifest.*\.zip$")))
                .times(..)
                .respond_with(status_code(404)),
        );
        server.expect(
            Expectation::matching(request::path(matches(r"^/manifest-[0-9.]+$")))
                .times(..)
                .respond_with(status_code(200).body("repository = {}")),
        );
        let vendor_dir = TempDir::new().unwrap();
        for rockspec in &rockspecs {
            vendor_dir
                .child(format!("{}@{}", rockspec.package(), rockspec.version()))
                .create_dir_all()
                .unwrap();
        }
        let data_dir = TempDir::new().unwrap();
        let config = config::Builder::default()
            .server(Some(Url::parse(&server.url_str("/")).unwrap()))
            .data_dir(Some(data_dir.to_path_buf()))
            .cache_dir(Some(data_dir.to_path_buf()))
            .vendor_dir(Some(vendor_dir.to_path_buf()))
            .lua_version(lua::detect::installed_version().or(Some(lua::Version::Lua51)))
            .user_tree(Some(user_tree.to_path_buf()))
            .build()
            .unwrap();

        TestInstall::new()
            .rockspecs(rockspecs)
            .config(&config)
            .install()
            .await
    }

    #[tokio::test]
    async fn installs_rockspecs_that_depend_on_each_other() {
        let user_tree = TempDir::new().unwrap();

        let installed = test_install(
            &user_tree,
            vec![
                rockspec("foo", "1.0.0-2", "'bar >= 1.0.0'"),
                rockspec("bar", "1.1.0-3", ""),
            ],
        )
        .await
        .unwrap();

        let packages = installed
            .iter()
            .map(|package| format!("{}@{}", package.name(), package.version()))
            .sorted()
            // `bar` is installed as an entrypoint and as a dependency of `foo`.
            .dedup()
            .collect_vec();
        assert_eq!(packages, vec!["bar@1.1.0-3", "foo@1.0.0-2"]);
        assert_eq!(std::fs::read_dir(user_tree.path()).unwrap().count(), 0);
    }

    #[tokio::test]
    async fn fails_if_a_dependency_does_not_exist() {
        let user_tree = TempDir::new().unwrap();
        let result = test_install(
            &user_tree,
            vec![rockspec("foo", "1.0.0-1", "'bar >= 1.0.0'")],
        )
        .await;
        assert!(matches!(result, Err(Error::Install(_))));
    }

    #[tokio::test]
    async fn fails_if_rockspecs_have_incompatible_versions() {
        let user_tree = TempDir::new().unwrap();
        let result = test_install(
            &user_tree,
            vec![
                rockspec("foo", "1.0.0-1", "'bar >= 2.0.0'"),
                rockspec("bar", "1.1.0-1", ""),
            ],
        )
        .await;
        assert!(matches!(result, Err(Error::Install(_))));
    }
}
