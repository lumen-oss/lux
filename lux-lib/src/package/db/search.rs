use miette::Diagnostic;
use thiserror::Error;

use super::PackageDB;
use crate::manifest;
use crate::operations::install;
use crate::package;
use crate::pipeline::discover::{self, FoundPackage};
use crate::remote;

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
pub enum Error {
    #[error("no rock that matches '{0}' found in the lockfile or in the manifests")]
    RockNotFound(package::Req),
    #[error("error when pulling manifest")]
    #[diagnostic(forward(0))]
    Manifest(#[from] manifest::Error),
}

impl PackageDB {
    /// Find a remote package that matches the requirement, returning the latest match.
    #[tracing::instrument(
          name = "Searching",
          level = "info",
          skip_all,
          fields(package = package_req.to_string()),
    )]
    pub(crate) async fn find(
        &self,
        package_req: &package::Req,
        filter: Option<remote::package::kind::FilterSpec>,
    ) -> Result<remote::Package, Error> {
        for provider in &self.providers {
            if let Some(package) = provider.find(package_req, filter.clone()).await? {
                return Ok(package);
            }
        }

        Err(Error::RockNotFound(package_req.clone()))
    }

    /// Resolves a package install spec to a package that is already available.
    pub(crate) async fn resolve(
        &self,
        spec: &install::Spec,
    ) -> Result<Option<FoundPackage>, discover::Error> {
        for provider in &self.providers {
            // Providers that can serve a package without downloading it (local packages)
            // resolve early.
            if let Some(found) = provider.resolve(spec).await? {
                return Ok(Some(found));
            }

            // Otherwise break on the first provider that has the package. The `break` prevents a
            // further invocation of `provider.resolve` on a provider we don't want.
            if provider.find(&spec.package, None).await?.is_some() {
                break;
            }
        }
        Ok(None)
    }

    /// Search for all packages that match the requirement.
    pub async fn search(
        &self,
        package_req: &package::Req,
    ) -> Result<Vec<(package::Name, Vec<package::Version>)>, Error> {
        self.query(Some(package_req)).await
    }

    /// List every package and its versions available from the configured servers.
    pub async fn list_all(&self) -> Result<Vec<(package::Name, Vec<package::Version>)>, Error> {
        self.query(None).await
    }

    async fn query(
        &self,
        package_req: Option<&package::Req>,
    ) -> Result<Vec<(package::Name, Vec<package::Version>)>, Error> {
        let mut results = Vec::new();
        for provider in &self.providers {
            results.extend(provider.search(package_req).await?);
        }
        Ok(results)
    }

    /// Find the latest version for a package by name.
    pub(crate) async fn latest_version(
        &self,
        rock_name: &package::Name,
    ) -> Option<package::Version> {
        self.latest_match(&rock_name.clone().into(), None)
            .await
            .map(|result| result.version().clone())
    }

    /// Find the latest package that matches the requirement.
    pub async fn latest_match(
        &self,
        package_req: &package::Req,
        filter: Option<remote::package::kind::FilterSpec>,
    ) -> Option<package::Spec> {
        match self.find(package_req, filter).await {
            Ok(result) => Some(result.spec),
            Err(_) => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{
        collections::{HashMap, HashSet},
        future::Future,
    };

    use proptest::prelude::*;
    use url::Url;

    use crate::{
        config,
        manifest::{metadata::Metadata, Manifest},
        package, remote,
    };

    use super::PackageDB;

    type Versions = HashMap<package::Version, Vec<remote::package::Kind>>;
    type Repository = HashMap<package::Name, Versions>;

    fn test_package_db(repository: Repository) -> PackageDB {
        let config = config::Builder::default()
            .lua_version(Some(crate::lua::Version::Lua51))
            .build()
            .expect("valid test config");
        PackageDB::from_manifest(
            Manifest::new(
                Url::parse("https://example.com").expect("valid url"),
                Metadata { repository },
                Default::default(),
            ),
            &config,
        )
    }

    fn block_on<F: Future>(future: F) -> F::Output {
        tokio::runtime::Builder::new_current_thread()
            .build()
            .expect("valid test runtime")
            .block_on(future)
    }

    fn arbitrary_version() -> impl Strategy<Value = package::Version> {
        (0u16..3, 0u16..3, 0u16..3, 1u16..3).prop_map(|(major, minor, patch, revision)| {
            format!("{major}.{minor}.{patch}-{revision}")
                .parse()
                .expect("valid test version")
        })
    }

    fn arbitrary_repository() -> impl Strategy<Value = Repository> {
        prop::collection::vec(
            (
                "[a-z]{1,6}",
                prop::collection::vec(arbitrary_version(), 0..4),
            ),
            0..6,
        )
        .prop_map(|entries| {
            let mut repository = Repository::new();
            for (name, versions) in entries {
                repository
                    .entry(package::Name::new(name))
                    .or_default()
                    .extend(versions.into_iter().map(|version| (version, Vec::new())));
            }
            repository
        })
    }

    proptest! {
        #[test]
        fn search_returns_sound_and_complete_results(
            repository in arbitrary_repository(),
            query in "[a-z]{0,3}",
            version_req in prop::option::of(prop::sample::select(vec![
                ">=1.0.0",
                "<2.0.0",
                "==1.2.3-1",
                "1.0.0-1",
            ])),
        ) {
            let package_db = test_package_db(repository.clone());
            let version_requirement = version_req.map(ToString::to_string);
            let package_req = package::Req::new(query.clone(), version_requirement)
                .expect("valid package requirement");

            let results = block_on(package_db.search(&package_req)).expect("search succeeds");

            let mut seen = HashSet::new();
            for (name, versions) in &results {
                prop_assert!(
                    name.to_string().contains(&query),
                    "{} does not contain {}",
                    name,
                    query
                );
                prop_assert!(seen.insert(name.clone()), "duplicate package {name}");
                for version in versions {
                    prop_assert!(
                        package_req.version_req().matches(version),
                        "version {version} of {name} does not match {}",
                        package_req.version_req()
                    );
                }
            }

            for (name, versions) in &repository {
                if !name.to_string().contains(&query) {
                    continue;
                }
                let returned_versions = results
                    .iter()
                    .find(|(returned, _)| returned == name)
                    .map(|(_, versions)| versions);
                prop_assert!(returned_versions.is_some(), "missing package {name}");
                let returned_versions = returned_versions.expect("checked above");
                for version in versions
                    .keys()
                    .filter(|version| package_req.version_req().matches(version))
                {
                    prop_assert!(
                        returned_versions.contains(version),
                        "missing version {version} of {name}"
                    );
                }
            }
        }
    }
}
