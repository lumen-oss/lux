use miette::Diagnostic;
use serde::{
    de::{self, Deserializer},
    Deserialize,
};
use serde_enum_str::{Deserialize_enum_str, Serialize_enum_str};
use std::{cmp::Ordering, collections::HashMap};
use strum::IntoEnumIterator;
use strum_macros::EnumIter;
use thiserror::Error;

use super::display;

mod overrides;
mod per_platform;
mod spec;

pub use overrides::{Overrides, WithOverrides};
pub use per_platform::PerPlatform;
pub use spec::Spec;

/// Identifier by a platform.
/// The `PartialOrd` instance views more specific platforms as `Greater`
#[derive(Deserialize_enum_str, Serialize_enum_str, PartialEq, Eq, Hash, Debug, Clone, EnumIter)]
#[serde(rename_all = "lowercase")]
#[strum(serialize_all = "lowercase")]
#[non_exhaustive]
pub enum Identifier {
    // TODO: Add undocumented platform identifiers from luarocks codebase?
    Unix,
    Windows,
    Win32,
    Cygwin,
    MacOSX,
    Linux,
    FreeBSD,
    #[serde(other)]
    Unknown(String),
}

impl Default for Identifier {
    fn default() -> Self {
        target_identifier()
    }
}

// Order by specificity -> less specific = `Less`
impl PartialOrd for Identifier {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        match (self, other) {
            (Identifier::Unix, Identifier::Cygwin) => Some(Ordering::Less),
            (Identifier::Unix, Identifier::MacOSX) => Some(Ordering::Less),
            (Identifier::Unix, Identifier::Linux) => Some(Ordering::Less),
            (Identifier::Unix, Identifier::FreeBSD) => Some(Ordering::Less),
            (Identifier::Windows, Identifier::Win32) => Some(Ordering::Greater),
            (Identifier::Win32, Identifier::Windows) => Some(Ordering::Less),
            (Identifier::Cygwin, Identifier::Unix) => Some(Ordering::Greater),
            (Identifier::MacOSX, Identifier::Unix) => Some(Ordering::Greater),
            (Identifier::Linux, Identifier::Unix) => Some(Ordering::Greater),
            (Identifier::FreeBSD, Identifier::Unix) => Some(Ordering::Greater),
            _ if self == other => Some(Ordering::Equal),
            _ => None,
        }
    }
}

/// Retrieves the platform identifier for the target platform
///
/// NOTE: This is the platform lux was built with.
/// As we don't support cross-compiling luarocks packages, we currently expect
/// users to use a version of lux that was built with the same platform
/// as the one they are targeting
fn target_identifier() -> Identifier {
    if cfg!(target_env = "msvc") {
        Identifier::Windows
    } else if cfg!(target_os = "linux") {
        Identifier::Linux
    } else if cfg!(target_os = "macos") || cfg!(target_vendor = "apple") {
        Identifier::MacOSX
    } else if cfg!(target_os = "freebsd") {
        Identifier::FreeBSD
    } else if which::which("cygpath").is_ok() {
        Identifier::Cygwin
    } else {
        Identifier::Unix
    }
}

impl Identifier {
    pub(crate) fn is_target(&self) -> bool {
        matches!(
            self,
            Self::Unix | Self::Windows | Self::Linux | Self::MacOSX | Self::FreeBSD | Self::Cygwin
        )
    }

    pub(crate) fn is_unix_family(&self) -> bool {
        matches!(
            self,
            Self::Unix | Self::Cygwin | Self::MacOSX | Self::Linux | Self::FreeBSD
        )
    }

    /// Get identifiers that are a subset of this identifier.
    /// For example, Unix is a subset of Linux
    pub fn get_subsets(&self) -> Vec<Self> {
        Identifier::iter()
            .filter(|identifier| identifier.is_subset_of(self))
            .collect()
    }

    /// Get identifiers that are an extension of this identifier.
    /// For example, Linux is an extension of Unix
    pub fn get_extended_platforms(&self) -> Vec<Self> {
        Identifier::iter()
            .filter(|identifier| identifier.is_extension_of(self))
            .collect()
    }

    /// e.g. Unix is a subset of Linux
    fn is_subset_of(&self, other: &Identifier) -> bool {
        self.partial_cmp(other) == Some(Ordering::Less)
    }

    /// e.g. Linux is an extension of Unix
    fn is_extension_of(&self, other: &Identifier) -> bool {
        self.partial_cmp(other) == Some(Ordering::Greater)
    }
}

/// Used to specify which platforms a rock can be built for
#[derive(Clone, Debug, PartialEq)]
pub struct Support {
    /// Do not match this platform
    platform_map: HashMap<Identifier, bool>,
}

impl Default for Support {
    fn default() -> Self {
        Self {
            platform_map: Identifier::iter()
                .filter(|identifier| !matches!(identifier, Identifier::Unknown(_)))
                .map(|identifier| (identifier, true))
                .collect(),
        }
    }
}

impl<'de> Deserialize<'de> for Support {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let platforms: Vec<String> = Vec::deserialize(deserializer)?;
        Self::parse(&platforms).map_err(de::Error::custom)
    }
}

impl display::AsLuaKV for Support {
    fn display_lua(&self) -> display::LuaKV {
        display::LuaKV {
            key: "supported_platforms".to_string(),
            value: display::LuaValue::List(
                self.platforms()
                    .iter()
                    .map(|(platform, supported)| {
                        display::LuaValue::String(format!(
                            "{}{}",
                            if *supported { "" } else { "!" },
                            platform,
                        ))
                    })
                    .collect(),
            ),
        }
    }
}

#[derive(Error, Debug, Diagnostic)]
#[non_exhaustive]
pub enum Error {
    #[error("error when parsing platform identifier: {0}")]
    ParseError(String),

    #[error("conflicting supported platform entries")]
    ConflictingEntries,
}

impl Support {
    fn validate_platforms(platforms: &[String]) -> Result<HashMap<Identifier, bool>, Error> {
        platforms
            .iter()
            .try_fold(HashMap::new(), |mut platforms, platform| {
                // Platform assertions can exist in one of the following forms:
                // - `platform` - a positive assertion for the platform (the platform must be present)
                // - `!platform` - a negative assertion for the platform (any platform *but* this one must be present)
                let (is_positive_assertion, platform) = platform
                    .strip_prefix('!')
                    .map(|str| (false, str))
                    .unwrap_or((true, platform));

                let platform_identifier = platform
                    .parse::<Identifier>()
                    .map_err(|err| Error::ParseError(err.to_string()))?;

                // If a platform with the same name exists already and is contradictory
                // then throw an error. An example of such a contradiction is e.g.:
                // [`win32`, `!win32`]
                if platforms
                    .get(&platform_identifier)
                    .unwrap_or(&is_positive_assertion)
                    != &is_positive_assertion
                {
                    return Err(Error::ConflictingEntries);
                }

                platforms.insert(platform_identifier.clone(), is_positive_assertion);

                let subset_or_extended_platforms = if is_positive_assertion {
                    platform_identifier.get_extended_platforms()
                } else {
                    platform_identifier.get_subsets()
                };

                for sub_platform in subset_or_extended_platforms {
                    if platforms
                        .get(&sub_platform)
                        .unwrap_or(&is_positive_assertion)
                        != &is_positive_assertion
                    {
                        // TODO(vhyrro): More detailed errors
                        return Err(Error::ConflictingEntries);
                    }

                    platforms.insert(sub_platform, is_positive_assertion);
                }

                Ok(platforms)
            })
    }

    pub fn parse(platforms: &[String]) -> Result<Self, Error> {
        // Platforms are matched in one of two ways: exclusively or inclusively.
        // If only positive matches are present, then the platforms are matched inclusively (as you only support the matches that you specified).
        // If any negative matches are present, then the platforms are matched exclusively (as you want to support any operating system *other* than the ones you negated).
        match platforms {
            [] => Ok(Self::default()),
            platforms if platforms.iter().any(|platform| platform.starts_with('!')) => {
                let mut platform_map = Self::validate_platforms(platforms)?;

                // Loop through all identifiers and set them to true if they are not present in
                // the map (exclusive matching).
                for identifier in Identifier::iter() {
                    if !matches!(identifier, Identifier::Unknown(_)) {
                        platform_map.entry(identifier).or_insert(true);
                    }
                }

                Ok(Self { platform_map })
            }
            // Only validate positive matches (inclusive matching)
            platforms => Ok(Self {
                platform_map: Self::validate_platforms(platforms)?,
            }),
        }
    }

    pub fn is_supported(&self, platform: &Identifier) -> bool {
        self.platform_map.get(platform).cloned().unwrap_or(false)
    }

    pub(crate) fn platforms(&self) -> &HashMap<Identifier, bool> {
        &self.platform_map
    }
}

pub trait PartialOverride: Sized {
    type Err: std::error::Error;

    fn apply_overrides(&self, override_val: &Self) -> Result<Self, Self::Err>;
}

#[cfg(test)]
mod tests {

    use super::*;
    use proptest::prelude::*;

    fn platform_identifier_strategy() -> impl Strategy<Value = Identifier> {
        prop_oneof![
            Just(Identifier::Unix),
            Just(Identifier::Windows),
            Just(Identifier::Win32),
            Just(Identifier::Cygwin),
            Just(Identifier::MacOSX),
            Just(Identifier::Linux),
            Just(Identifier::FreeBSD),
        ]
    }

    #[tokio::test]
    async fn sort_platform_identifier_more_specific_last() {
        let mut platforms = vec![Identifier::Cygwin, Identifier::Linux, Identifier::Unix];
        platforms.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        assert_eq!(
            platforms,
            vec![Identifier::Unix, Identifier::Cygwin, Identifier::Linux]
        );
        let mut platforms = vec![Identifier::Windows, Identifier::Win32];
        platforms.sort_by(|a, b| a.partial_cmp(b).unwrap_or(Ordering::Equal));
        assert_eq!(platforms, vec![Identifier::Win32, Identifier::Windows])
    }

    #[tokio::test]
    async fn test_is_subset_of() {
        assert!(Identifier::Unix.is_subset_of(&Identifier::Linux));
        assert!(Identifier::Unix.is_subset_of(&Identifier::MacOSX));
        assert!(!Identifier::Linux.is_subset_of(&Identifier::Unix));
    }

    #[tokio::test]
    async fn test_is_extension_of() {
        assert!(Identifier::Linux.is_extension_of(&Identifier::Unix));
        assert!(Identifier::MacOSX.is_extension_of(&Identifier::Unix));
        assert!(!Identifier::Unix.is_extension_of(&Identifier::Linux));
    }

    #[tokio::test]
    async fn per_platform() {
        let foo = PerPlatform {
            default: "default",
            per_platform: vec![
                (Identifier::Unix, "unix"),
                (Identifier::FreeBSD, "freebsd"),
                (Identifier::Cygwin, "cygwin"),
                (Identifier::Linux, "linux"),
            ]
            .into_iter()
            .collect(),
        };
        assert_eq!(*foo.get(&Identifier::MacOSX), "unix");
        assert_eq!(*foo.get(&Identifier::Linux), "linux");
        assert_eq!(*foo.get(&Identifier::FreeBSD), "freebsd");
        assert_eq!(*foo.get(&Identifier::Cygwin), "cygwin");
        assert_eq!(*foo.get(&Identifier::Windows), "default");
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn test_target_identifier() {
        run_test_target_identifier(Identifier::Linux)
    }

    #[cfg(target_os = "macos")]
    #[tokio::test]
    async fn test_target_identifier() {
        run_test_target_identifier(Identifier::MacOSX)
    }

    #[cfg(target_env = "msvc")]
    #[tokio::test]
    async fn test_target_identifier() {
        run_test_target_identifier(Identifier::Windows)
    }

    #[cfg(target_os = "android")]
    #[tokio::test]
    async fn test_target_identifier() {
        run_test_target_identifier(Identifier::Unix)
    }

    fn run_test_target_identifier(expected: Identifier) {
        assert_eq!(expected, target_identifier());
    }

    proptest! {
        #[test]
        fn supported_platforms(identifier in platform_identifier_strategy()) {
            let identifier_str = identifier.to_string();
            let platforms = vec![identifier_str];
            let platform_support = Support::parse(&platforms).unwrap();
            prop_assert!(platform_support.is_supported(&identifier))
        }

        #[test]
        fn unsupported_platforms_only(unsupported in platform_identifier_strategy(), supported in platform_identifier_strategy()) {
            if supported == unsupported
                || unsupported.is_extension_of(&supported) {
                return Ok(());
            }
            let identifier_str = format!("!{unsupported}");
            let platforms = vec![identifier_str];
            let platform_support = Support::parse(&platforms).unwrap();
            prop_assert!(!platform_support.is_supported(&unsupported));
            prop_assert!(platform_support.is_supported(&supported))
        }

        #[test]
        fn supported_and_unsupported_platforms(unsupported in platform_identifier_strategy(), unspecified in platform_identifier_strategy()) {
            if unspecified == unsupported
                || unsupported.is_extension_of(&unspecified) {
                return Ok(());
            }
            let supported_str = unspecified.to_string();
            let unsupported_str = format!("!{unsupported}");
            let platforms = vec![supported_str, unsupported_str];
            let platform_support = Support::parse(&platforms).unwrap();
            prop_assert!(platform_support.is_supported(&unspecified));
            prop_assert!(!platform_support.is_supported(&unsupported));
        }

        #[test]
        fn all_platforms_supported_if_none_are_specified(identifier in platform_identifier_strategy()) {
            let platforms = vec![];
            let platform_support = Support::parse(&platforms).unwrap();
            prop_assert!(platform_support.is_supported(&identifier))
        }

        #[test]
        fn conflicting_platforms(identifier in platform_identifier_strategy()) {
            let identifier_str = identifier.to_string();
            let identifier_str_negated = format!("!{identifier}");
            let platforms = vec![identifier_str, identifier_str_negated];
            let _ = Support::parse(&platforms).unwrap_err();
        }

        #[test]
        fn extended_platforms_supported_if_supported(identifier in platform_identifier_strategy()) {
            let identifier_str = identifier.to_string();
            let platforms = vec![identifier_str];
            let platform_support = Support::parse(&platforms).unwrap();
            for identifier in identifier.get_extended_platforms() {
                prop_assert!(platform_support.is_supported(&identifier))
            }
        }

        #[test]
        fn sub_platforms_unsupported_if_unsupported(identifier in platform_identifier_strategy()) {
            let identifier_str = format!("!{identifier}");
            let platforms = vec![identifier_str];
            let platform_support = Support::parse(&platforms).unwrap();
            for identifier in identifier.get_subsets() {
                prop_assert!(!platform_support.is_supported(&identifier))
            }
        }

        #[test]
        fn conflicting_extended_platform_definitions(identifier in platform_identifier_strategy()) {
            let extended_platforms = identifier.get_extended_platforms();
            if extended_platforms.is_empty() {
                return Ok(());
            }
            let supported_str = identifier.to_string();
            let mut platforms: Vec<String> = extended_platforms.into_iter().map(|ident| format!("!{ident}")).collect();
            platforms.push(supported_str);
            let _ = Support::parse(&platforms).unwrap_err();
        }
    }
}
