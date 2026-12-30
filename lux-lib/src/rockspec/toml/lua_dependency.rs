use std::collections::BTreeMap;
use std::path::PathBuf;

use itertools::Itertools;
use serde::{de, Deserialize, Deserializer};

use crate::git;
use crate::lockfile::{OptState, PinnedState};
use crate::package;
use crate::rockspec::{self, lua_dependency, lua_dependency::Spec};
use crate::wally;

#[derive(Deserialize)]
#[serde(untagged)]
#[allow(clippy::large_enum_variant)]
enum DependencyEntry {
    Simple(package::VersionReq),
    Detailed(DependencyTableEntry),
}

#[derive(Debug, Deserialize)]
struct DependencyTableEntry {
    #[serde(default)]
    version: Option<package::VersionReq>,
    #[serde(default)]
    opt: Option<bool>,
    #[serde(default)]
    pin: Option<bool>,
    #[serde(default)]
    git: Option<git::remote::Shorthand>,
    #[serde(default)]
    path: Option<PathBuf>,
    #[serde(default)]
    rev: Option<String>,
    #[serde(default)]
    wally: Option<wally::package::Req>,
}

pub(crate) fn parse_map_to_dependency_vec_opt<'de, D>(
    deserializer: D,
) -> Result<Option<Vec<lua_dependency::Spec>>, D::Error>
where
    D: Deserializer<'de>,
{
    let packages: Option<BTreeMap<package::Name, DependencyEntry>> =
        Option::deserialize(deserializer)?;

    match packages {
        None => Ok(None),
        Some(packages) => packages
            .into_iter()
            .map(|(name, entry)| dependency_spec(name, entry).map_err(de::Error::custom))
            .try_collect()
            .map(Some),
    }
}

fn dependency_spec(name: package::Name, entry: DependencyEntry) -> Result<Spec, String> {
    match entry {
        DependencyEntry::Simple(version_req) => Ok(package::Req { name, version_req }.into()),
        DependencyEntry::Detailed(entry) => {
            let DependencyTableEntry {
                version,
                opt,
                pin,
                git,
                path,
                rev,
                wally,
            } = entry;
            let (version_req, source) = dependency_source(&name, version, git, path, rev, wally)?;
            Ok(lua_dependency::Spec {
                package_req: package::Req { name, version_req },
                opt: OptState::from(opt.unwrap_or(false)),
                pin: PinnedState::from(pin.unwrap_or(false)),
                source,
            })
        }
    }
}

fn dependency_source(
    name: &package::Name,
    version: Option<package::VersionReq>,
    git: Option<git::remote::Shorthand>,
    path: Option<PathBuf>,
    rev: Option<String>,
    wally: Option<wally::package::Req>,
) -> Result<(package::VersionReq, Option<rockspec::source::Spec>), String> {
    if let Some(wally) = wally {
        if version.is_some() || git.is_some() || rev.is_some() || path.is_some() {
            return Err(format!(
                "dependency '{}' specifies 'wally', which cannot be combined with 'version', 'git', 'rev', or 'path'",
                name
            ));
        }
        return Ok((
            package::VersionReq::SemVer(wally.version_req().clone()),
            Some(rockspec::source::Spec::Wally(wally)),
        ));
    }

    let version = version
        .ok_or_else(|| format!("dependency '{name}' is missing a 'version' or 'wally' field"))?;
    let source = match (git, rev, path) {
        (None, None, None) => None,
        (None, Some(_), None) => {
            return Err(format!(
                "dependency {} specifies a 'rev', but missing a 'git' field",
                name
            ))
        }
        (Some(git), Some(rev), None) => Some(rockspec::source::Spec::Git(git::Source {
            url: git.into(),
            git_ref: Some(git::Ref::Tag(rev)),
        })),
        (Some(git), None, None) => Some(rockspec::source::Spec::Git(git::Source {
            url: git.into(),
            git_ref: Some(git::Ref::Tag(
                version
                    .clone()
                    .to_string()
                    .trim_start_matches("=")
                    .to_string(),
            )),
        })),
        (None, None, Some(path)) => Some(rockspec::source::Spec::File(path)),
        (_, _, Some(_)) => {
            return Err(format!(
                "dependency '{}' specifies a 'path', which cannot be combined with 'git' or 'rev'",
                name
            ))
        }
    };
    Ok((version, source))
}
