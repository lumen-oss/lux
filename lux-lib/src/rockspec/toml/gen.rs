use crate::package;
use std::{
    path::{Path, PathBuf},
    str::FromStr,
};

use crate::{
    rockspec,
    variables::{self, Environment, GetVariableError, HasVariables},
};
use ::serde::Deserialize;
use git2::Repository;
use miette::Diagnostic;
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, PartialEq, Deserialize, Serialize, Clone, Default)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
/// Template for generating a remote rockspec source
///
/// Variables that can be substituted in each of the fields:
/// - `$(PACKAGE)`: Package name
/// - `$(VERSION)`: Package version
/// - `$(REF)`: Git tag or revision (prioritising tags if present)
///
/// Fields can also be substituted with environment variables.
pub(crate) struct RockSourceTemplate {
    /// URL template for `SemVer` releases
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<String>,

    /// URL template for `DevVer` releases
    #[serde(skip_serializing_if = "Option::is_none")]
    dev: Option<String>,

    /// File name of the source archive.
    /// Can be omitted if it can be inferred from the generated URL.
    #[serde(skip_serializing_if = "Option::is_none")]
    file: Option<PathBuf>,

    /// Name of the directory created when the source archive is unpacked.
    /// Can be omitted if it can be inferred from the `file` field.
    #[serde(skip_serializing_if = "Option::is_none")]
    dir: Option<PathBuf>,

    /// The tag or revision to be checked out if the source URL is a git source.
    /// If unset, Lux will try to auto-detect it.
    #[serde(skip_serializing_if = "Option::is_none")]
    tag: Option<String>,

    /// The branch to be checked out if the source URL is a git source.
    #[serde(skip_serializing_if = "Option::is_none")]
    branch: Option<String>,
}

impl rockspec::platform::PartialOverride for RockSourceTemplate {
    type Err = std::convert::Infallible;

    fn apply_overrides(&self, override_template: &Self) -> Result<Self, Self::Err> {
        let (tag, branch) = match (&override_template.tag, &override_template.branch) {
            (Some(tag), _) => (Some(tag.clone()), None),
            (_, Some(branch)) => (None, Some(branch.clone())),
            (None, None) => (self.tag.clone(), self.branch.clone()),
        };
        Ok(Self {
            url: override_template
                .url
                .as_ref()
                .or(self.url.as_ref())
                .cloned(),
            dev: override_template
                .dev
                .as_ref()
                .or(self.dev.as_ref())
                .cloned(),
            file: override_template
                .file
                .as_ref()
                .or(self.file.as_ref())
                .cloned(),
            dir: override_template
                .dir
                .as_ref()
                .or(self.dir.as_ref())
                .cloned(),
            tag,
            branch,
        })
    }
}

#[derive(Debug, Error, Diagnostic)]
pub enum GenerateSourceError {
    #[error(
        "unsupported version {0}.\nCan only generate source for SemVer versions, 'dev' or 'scm'."
    )]
    StringVer(String),
    #[error("need a `source.url` (release URL) in lux.toml for SemVer versions.")]
    MissingReleaseUrl(String),
    #[error("need a `source.dev` (dev/scm URL) in lux.toml for dev versions.")]
    MissingDevUrl(String),
    #[error("error substituting project source variables")]
    #[diagnostic(forward(0))]
    VariableSubstitution(#[from] variables::Error),
    #[error("error parsing source URL from template")]
    #[diagnostic(forward(0))]
    SourceUrl(#[from] rockspec::source::UrlError),
    #[error("error generating git source URL")]
    Git(#[from] git2::Error),
    #[error("refusing to generate nondeterministic rockspec with git source.\nSupply a `source.tag` parameter.")]
    NonDeterministicGitSource,
    #[error("file:// source URLs cannot be resolved without a project directory")]
    UnsupportedFileSource,
}

/// Helper for substituting git variables from a git project
#[derive(Debug)]
struct GitProject<'a>(&'a Path);

impl HasVariables for GitProject<'_> {
    #[tracing::instrument(level = "trace")]
    fn get_variable(&self, input: &str) -> Result<Option<String>, GetVariableError> {
        Ok(match input {
            "REF" => {
                let repo = find_git_repo(self.0).map_err(GetVariableError::new)?;
                Some(current_tag_or_revision(&repo).map_err(GetVariableError::new)?)
            }
            _ => None,
        })
    }
}

fn find_git_repo(path: impl AsRef<Path>) -> Result<Repository, git2::Error> {
    let mut path: PathBuf = path.as_ref().to_path_buf();
    loop {
        match Repository::open(&path) {
            Ok(repo) => return Ok(repo),
            Err(err) => {
                if !path.pop() {
                    return Err(err);
                }
            }
        }
    }
}

enum SourceContext<'a> {
    Static,
    Project(&'a Path),
}

impl RockSourceTemplate {
    pub(crate) fn new(
        url: Option<String>,
        dev: Option<String>,
        file: Option<PathBuf>,
        dir: Option<PathBuf>,
        tag: Option<String>,
        branch: Option<String>,
    ) -> Self {
        Self {
            url,
            dev,
            file,
            dir,
            tag,
            branch,
        }
    }

    pub(crate) fn try_generate(
        &self,
        project_root: &Path,
        package: &package::Name,
        version: &package::Version,
    ) -> Result<rockspec::source::internal::Spec, GenerateSourceError> {
        let package_spec = package::Spec::new(package.clone(), version.clone());
        let environment = Environment {};
        let git = GitProject(project_root);
        self.try_generate_with(
            &package_spec,
            &[&package_spec, &environment, &git],
            SourceContext::Project(project_root),
        )
    }

    pub(crate) fn try_generate_static(
        &self,
        package: &package::Name,
        version: &package::Version,
    ) -> Result<rockspec::source::internal::Spec, GenerateSourceError> {
        let package_spec = package::Spec::new(package.clone(), version.clone());
        self.try_generate_with(&package_spec, &[&package_spec], SourceContext::Static)
    }

    fn try_generate_with(
        &self,
        package_spec: &package::Spec,
        variables: &[&dyn HasVariables],
        context: SourceContext,
    ) -> Result<rockspec::source::internal::Spec, GenerateSourceError> {
        let version = package_spec.version();
        let url_template_str = match version {
            package::Version::SemVer(ver) => self
                .url
                .as_ref()
                .ok_or(GenerateSourceError::MissingReleaseUrl(ver.to_string())),
            package::Version::DevVer(ver) => self
                .dev
                .as_ref()
                .ok_or(GenerateSourceError::MissingDevUrl(ver.to_string())),
            package::Version::StringVer(ver) => {
                Err(GenerateSourceError::StringVer(ver.to_string()))
            }
        }?;
        let url_str = variables::substitute(variables, url_template_str)?;
        if url_str.starts_with("file://") && matches!(context, SourceContext::Static) {
            return Err(GenerateSourceError::UnsupportedFileSource);
        }
        let dir = match self.dir.as_ref() {
            Some(dir) => Some(variables::substitute(variables, &dir.to_string_lossy())?.into()),
            None => None,
        };
        let file = match self.file.as_ref() {
            Some(file) => Some(variables::substitute(variables, &file.to_string_lossy())?.into()),
            None => None,
        };
        let tag = match self.tag.as_ref() {
            Some(tag) => Some(variables::substitute(variables, tag)?),
            None => None,
        };
        let branch = match self.branch.as_ref() {
            Some(branch) => Some(variables::substitute(variables, branch)?),
            None => None,
        };
        match rockspec::source::internal::SourceUrl::from_str(&url_str)? {
            rockspec::source::internal::SourceUrl::File(_)
            | rockspec::source::internal::SourceUrl::Url(_) => {
                Ok(rockspec::source::internal::Spec {
                    url: Some(url_str.to_string()),
                    file,
                    dir,
                    branch,
                    tag,
                })
            }
            rockspec::source::internal::SourceUrl::Git(_)
                if self.tag.is_none() && self.branch.is_none() =>
            {
                match context {
                    SourceContext::Project(project_root) => {
                        let repo = find_git_repo(project_root)
                            .map_err(|_| GenerateSourceError::NonDeterministicGitSource)?;
                        let tag_or_rev = current_tag_or_revision(&repo)?;
                        Ok(rockspec::source::internal::Spec {
                            url: Some(url_str.to_string()),
                            tag: Some(tag_or_rev),
                            file,
                            dir,
                            branch: None,
                        })
                    }
                    SourceContext::Static => Err(GenerateSourceError::NonDeterministicGitSource),
                }
            }
            rockspec::source::internal::SourceUrl::Git(_) => Ok(rockspec::source::internal::Spec {
                url: Some(url_str.to_string()),
                file,
                dir,
                tag,
                branch,
            }),
        }
    }
}

#[derive(Debug, PartialEq, Deserialize, Serialize, Clone, Default)]
pub(crate) struct PackageVersionTemplate(Option<package::Version>);

#[derive(Debug, Error, Diagnostic)]
pub enum GenerateVersionError {
    #[error("error generating version from git repository metadata")]
    Git(#[from] git2::Error),
    #[error("error parsing version from git ref")]
    #[diagnostic(forward(0))]
    PackageVersionParse(#[from] package::version::Error),
}

impl PackageVersionTemplate {
    pub(crate) fn from_version(version: package::Version) -> Self {
        Self(Some(version))
    }

    pub(crate) fn explicit_version(&self) -> Option<package::Version> {
        self.0.clone()
    }

    pub(crate) fn try_generate(
        &self,
        project_root: &Path,
        specrev: Option<package::version::SpecRev>,
    ) -> Result<package::Version, GenerateVersionError> {
        if let Some(version) = &self.0 {
            return Ok(specrev.map_or_else(
                || version.clone(),
                |specrev| version.clone().with_specrev(specrev),
            ));
        }
        let specrev = specrev.unwrap_or_default();
        let repo = find_git_repo(project_root)?;
        if let Some(version) = version_from_semver_tag(&repo, &specrev)? {
            Ok(version)
        } else {
            Ok(package::Version::default_dev_version_with_specrev(specrev))
        }
    }
}

/// Searches the current HEAD for SemVer tags and returns the first one found.
fn version_from_semver_tag(
    repo: &Repository,
    specrev: &package::version::SpecRev,
) -> Result<Option<package::Version>, git2::Error> {
    let head = repo.head()?;
    let current_rev = head
        .target()
        .ok_or_else(|| git2::Error::from_str("No HEAD target"))?;
    let mut result = None;
    repo.tag_foreach(|oid, name| {
        let name = std::str::from_utf8(name).ok().map(|x| x.to_string());
        let target = find_commit_id(repo, oid);
        if let (Some(tag_name), Some(target_rev)) = (name, target) {
            let tag_name = tag_name.trim_start_matches("refs/tags/");
            if target_rev == current_rev {
                let tag_name = tag_name.trim_start_matches("v");
                let version_str = format!("{}-{specrev}", tag_name);
                if let Ok(version @ package::Version::SemVer(_)) =
                    package::Version::parse(&version_str)
                {
                    result = Some(version);
                    return false; // stop iteration
                }
            }
        }
        true // continue iteration
    })?;
    Ok(result)
}

/// Searches the current HEAD for a tag, and if found, returns it.
/// Prioritises SemVer tags.
/// Returns the HEAD's commit SHA if no tag is found.
fn current_tag_or_revision(repo: &Repository) -> Result<String, git2::Error> {
    let head = repo.head()?;
    let current_rev = head
        .target()
        .ok_or_else(|| git2::Error::from_str("No HEAD target"))?;
    let mut semver_tag = None;
    let mut fallback_tag = None;
    repo.tag_foreach(|oid, name| {
        let name = std::str::from_utf8(name).ok().map(|x| x.to_string());
        let target = find_commit_id(repo, oid);
        if let (Some(tag_name), Some(target_rev)) = (name, target) {
            let tag_name = tag_name.trim_start_matches("refs/tags/");
            if target_rev == current_rev {
                if package::Version::parse(tag_name.trim_start_matches("v"))
                    .is_ok_and(|version| version.is_semver())
                {
                    semver_tag = Some(tag_name.to_string());
                    return false; // stop iteration
                }
                fallback_tag = Some(tag_name.to_string());
            }
        }
        true // continue iteration
    })?;
    Ok(semver_tag
        .or(fallback_tag)
        .unwrap_or(current_rev.to_string()))
}

fn find_commit_id(repo: &Repository, tag_or_commit_oid: git2::Oid) -> Option<git2::Oid> {
    // HACK: The Oids passed to git2's tag_foreach callback apparently aren't always tag Oids
    repo.find_tag(tag_or_commit_oid)
        .map(|tag| tag.target_id())
        .or_else(|_| {
            repo.find_commit(tag_or_commit_oid)
                .map(|_| tag_or_commit_oid)
        })
        .ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rockspec::platform::PartialOverride;

    #[test]
    fn source_template_overrides_inherit_fields_and_clear_opposite_git_ref() {
        let base = RockSourceTemplate {
            url: Some("base-url".into()),
            dev: Some("base-dev".into()),
            file: Some("base-file".into()),
            dir: Some("base-dir".into()),
            tag: Some("base-tag".into()),
            branch: Some("base-branch".into()),
        };

        let with_branch = base
            .apply_overrides(&RockSourceTemplate {
                branch: Some("override-branch".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(with_branch.url, base.url);
        assert_eq!(with_branch.dev, base.dev);
        assert_eq!(with_branch.file, base.file);
        assert_eq!(with_branch.dir, base.dir);
        assert_eq!(with_branch.tag, None);
        assert_eq!(with_branch.branch, Some("override-branch".into()));

        let with_tag = base
            .apply_overrides(&RockSourceTemplate {
                tag: Some("override-tag".into()),
                ..Default::default()
            })
            .unwrap();
        assert_eq!(with_tag.url, base.url);
        assert_eq!(with_tag.dev, base.dev);
        assert_eq!(with_tag.file, base.file);
        assert_eq!(with_tag.dir, base.dir);
        assert_eq!(with_tag.tag, Some("override-tag".into()));
        assert_eq!(with_tag.branch, None);
    }

    #[test]
    fn explicit_version_uses_requested_specrev() {
        for (version, specrev, expected) in [("0.0.3", 3u16, "0.0.3-3"), ("1", 2, "1-2")] {
            let template = PackageVersionTemplate(Some(package::Version::parse(version).unwrap()));
            let generated = template
                .try_generate(Path::new("."), Some(specrev.into()))
                .unwrap();
            assert_eq!(generated.to_string(), expected);
        }
    }
}
