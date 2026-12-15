use std::collections::HashMap;

use serde::{
    de::{self, DeserializeOwned, IntoDeserializer, Visitor},
    Deserialize, Deserializer,
};

use super::{Identifier, PartialOverride, PerPlatform};
use crate::rockspec::{
    self,
    serde_util::{self, LuaValueSeed},
    toml::lua_dependency::parse_map_to_dependency_vec_opt,
};

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct Overrides {
    #[serde(default)]
    pub(crate) source: Option<crate::rockspec::toml::RockSourceTemplate>,
    #[serde(default, deserialize_with = "parse_map_to_dependency_vec_opt")]
    pub(crate) dependencies: Option<Vec<rockspec::lua_dependency::Spec>>,
    #[serde(default, deserialize_with = "parse_map_to_dependency_vec_opt")]
    pub(crate) build_dependencies: Option<Vec<rockspec::lua_dependency::Spec>>,
    #[serde(default)]
    pub(crate) external_dependencies: Option<HashMap<String, rockspec::external_dependency::Spec>>,
    #[serde(default, deserialize_with = "parse_map_to_dependency_vec_opt")]
    pub(crate) test_dependencies: Option<Vec<rockspec::lua_dependency::Spec>>,
    #[serde(default)]
    pub(crate) build: Option<rockspec::build::internal::Spec>,
    #[serde(default)]
    pub(crate) test: Option<rockspec::test::internal::Spec>,
    #[serde(default)]
    pub(crate) deploy: Option<rockspec::deploy::Spec>,
}

impl Overrides {
    pub(crate) fn merge(&mut self, other: Self) {
        self.source = other.source.or(self.source.take());
        self.dependencies = other.dependencies.or(self.dependencies.take());
        self.build_dependencies = other.build_dependencies.or(self.build_dependencies.take());
        self.external_dependencies = other
            .external_dependencies
            .or(self.external_dependencies.take());
        self.test_dependencies = other.test_dependencies.or(self.test_dependencies.take());
        self.build = other.build.or(self.build.take());
        self.test = other.test.or(self.test.take());
        self.deploy = other.deploy.or(self.deploy.take());
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct WithOverrides<T> {
    pub(crate) base: Option<T>,
    pub(crate) overrides: HashMap<Identifier, T>,
}

impl<T> WithOverrides<T>
where
    T: PartialOverride + Clone,
{
    pub(crate) fn resolve(self) -> Result<PerPlatform<T>, T::Err>
    where
        T: Default,
    {
        let WithOverrides { base, overrides } = self;
        let default = base.unwrap_or_default();
        let raw: HashMap<Identifier, T> = overrides;
        let mut per_platform: HashMap<Identifier, T> = HashMap::new();
        for (platform, overrides) in raw.clone() {
            let overridden = default.apply_overrides(&overrides)?;
            per_platform.insert(platform, overridden);
        }
        for (platform, overrides) in raw {
            for extended_platform in platform.get_extended_platforms() {
                if let Some(extended_overrides) = per_platform.get(&extended_platform).cloned() {
                    per_platform.insert(
                        extended_platform,
                        extended_overrides.apply_overrides(&overrides)?,
                    );
                }
            }
        }
        Ok(PerPlatform {
            default,
            per_platform,
        })
    }
}

impl<'de, T> Deserialize<'de> for WithOverrides<T>
where
    T: DeserializeOwned + Default,
{
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        deserializer.deserialize_any(WithOverridesVisitor(std::marker::PhantomData))
    }
}

struct WithOverridesVisitor<T>(std::marker::PhantomData<T>);

impl<'de, T> Visitor<'de> for WithOverridesVisitor<T>
where
    T: DeserializeOwned + Default,
{
    type Value = WithOverrides<T>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a table or nil")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: de::MapAccess<'de>,
    {
        use serde_value::Value;

        let mut platforms_val: Option<Value> = None;
        let mut other_entries: Vec<(Value, Value)> = Vec::new();

        while let Some(key) = map.next_key_seed(LuaValueSeed)? {
            if key == Value::String("platforms".to_string()) {
                platforms_val = Some(map.next_value_seed(LuaValueSeed)?);
            } else {
                other_entries.push((key, map.next_value_seed(LuaValueSeed)?));
            }
        }

        let has_platform_table = matches!(
            &platforms_val,
            Some(value) if !matches!(value, Value::Unit)
        );
        let base = if other_entries.is_empty() {
            if has_platform_table {
                None
            } else {
                Some(T::default())
            }
        } else {
            let obj =
                serde_util::normalize_lua_value(Value::Map(other_entries.into_iter().collect()));
            Some(T::deserialize(obj.into_deserializer()).map_err(de::Error::custom)?)
        };

        let overrides = match platforms_val {
            Some(val) => match val {
                Value::Map(_) => val
                    .deserialize_into::<HashMap<Identifier, T>>()
                    .map_err(de::Error::custom)?,
                Value::Unit => HashMap::default(),
                val => {
                    return Err(de::Error::custom(format!(
                        "Expected platforms to be a table or nil, but got {val:?}",
                    )))
                }
            },
            None => HashMap::default(),
        };

        Ok(WithOverrides { base, overrides })
    }

    fn visit_seq<A>(self, seq: A) -> Result<Self::Value, A::Error>
    where
        A: de::SeqAccess<'de>,
    {
        let base = T::deserialize(de::value::SeqAccessDeserializer::new(seq))?;
        Ok(WithOverrides {
            base: Some(base),
            overrides: HashMap::default(),
        })
    }

    fn visit_unit<E>(self) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(WithOverrides {
            base: None,
            overrides: HashMap::default(),
        })
    }

    fn visit_bytes<E>(self, v: &[u8]) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        let s = std::str::from_utf8(v).map_err(de::Error::custom)?;
        self.visit_str(s)
    }

    fn visit_byte_buf<E>(self, v: Vec<u8>) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        self.visit_bytes(&v)
    }

    fn visit_str<E>(self, v: &str) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        let base = T::deserialize(v.into_deserializer())?;
        Ok(WithOverrides {
            base: Some(base),
            overrides: HashMap::default(),
        })
    }
}
