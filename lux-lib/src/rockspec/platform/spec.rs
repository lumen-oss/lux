use std::collections::HashMap;

use serde::{Deserialize, Deserializer};

use super::{Identifier, Overrides, PerPlatform, WithOverrides};
use crate::rockspec;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spec {
    pub(crate) entries: HashMap<Identifier, Overrides>,
}

impl Spec {
    pub fn merge(mut self, other: Self) -> Self {
        for (identifier, overrides) in other.entries {
            self.entries.entry(identifier).or_default().merge(overrides);
        }
        self
    }

    pub fn resolve<T: rockspec::platform::PartialOverride + Clone + Default>(
        &self,
        base: &T,
        field: impl Fn(&Overrides) -> Option<&T>,
    ) -> Result<PerPlatform<T>, T::Err> {
        WithOverrides {
            base: Some(base.clone()),
            overrides: self
                .entries
                .iter()
                .filter_map(|(identifier, overrides)| {
                    field(overrides).map(|value| (identifier.clone(), value.clone()))
                })
                .collect(),
        }
        .resolve()
    }
}

impl<'de> Deserialize<'de> for Spec {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        Ok(Spec {
            entries: HashMap::deserialize(deserializer)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rockspec::deploy;
    use proptest::prelude::*;
    use std::convert::Infallible;

    #[derive(Clone, Debug, Default, PartialEq)]
    struct TestValue(usize);

    impl rockspec::platform::PartialOverride for TestValue {
        type Err = Infallible;

        fn apply_overrides(&self, override_val: &Self) -> Result<Self, Self::Err> {
            Ok(override_val.clone())
        }
    }

    fn unrelated_identifier_strategy() -> impl Strategy<Value = Identifier> {
        prop_oneof![
            Just(Identifier::Windows),
            Just(Identifier::Cygwin),
            Just(Identifier::MacOSX),
            Just(Identifier::Linux),
            Just(Identifier::FreeBSD),
        ]
    }

    proptest! {
        #[test]
        fn from_overrides_affects_only_matching_platforms(
            base in any::<usize>(),
            override_value in any::<usize>(),
            selected in prop::collection::vec((unrelated_identifier_strategy(), any::<bool>()), 0..=5),
        ) {
            let mut selection: HashMap<Identifier, bool> = HashMap::new();
            for (identifier, selected) in selected {
                selection.insert(identifier, selected);
            }
            let overrides: HashMap<Identifier, TestValue> = selection
                .iter()
                .filter(|(_, selected)| **selected)
                .map(|(identifier, _)| (identifier.clone(), TestValue(override_value)))
                .collect();
            let resolved = WithOverrides {
                base: Some(TestValue(base)),
                overrides: overrides.clone(),
            }
            .resolve()
            .unwrap();
            for identifier in [
                Identifier::Windows,
                Identifier::Cygwin,
                Identifier::MacOSX,
                Identifier::Linux,
                Identifier::FreeBSD,
            ] {
                let expected = overrides
                    .get(&identifier)
                    .cloned()
                    .unwrap_or(TestValue(base));
                prop_assert_eq!(resolved.get(&identifier), &expected);
            }
        }

        #[test]
        fn resolve_uses_deploy_overrides_for_selected_platforms(
            base in any::<bool>(),
            override_value in any::<bool>(),
            selected in prop::collection::vec((unrelated_identifier_strategy(), any::<bool>()), 0..=5),
        ) {
            let mut selection: HashMap<Identifier, bool> = HashMap::new();
            for (identifier, selected) in selected {
                selection.insert(identifier, selected);
            }
            let entries = selection
                .into_iter()
                .filter(|(_, selected)| *selected)
                .map(|(identifier, _)| {
                    (
                        identifier,
                        Overrides {
                            deploy: Some(deploy::Spec {
                                wrap_bin_scripts: override_value,
                            }),
                            ..Default::default()
                        },
                    )
                })
                .collect::<HashMap<_, _>>();
            let platforms = Spec { entries };
            let resolved = platforms
                .resolve(&deploy::Spec {
                    wrap_bin_scripts: base,
                }, |overrides| overrides.deploy.as_ref())
                .unwrap();
            for identifier in [
                Identifier::Windows,
                Identifier::Cygwin,
                Identifier::MacOSX,
                Identifier::Linux,
                Identifier::FreeBSD,
            ] {
                let expected = if platforms.entries.contains_key(&identifier) {
                    override_value
                } else {
                    base
                };
                prop_assert_eq!(resolved.get(&identifier).wrap_bin_scripts, expected);
            }
        }
    }
}
