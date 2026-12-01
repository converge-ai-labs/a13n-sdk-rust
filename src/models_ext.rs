//! Shared semantics for generated data models.
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A nullable PATCH field: leave unchanged, clear, or replace.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Patch<T> {
    #[default]
    Omit,
    Null,
    Value(T),
}
impl<T> Patch<T> {
    pub fn is_omit(&self) -> bool {
        matches!(self, Self::Omit)
    }
}
impl<T> From<T> for Patch<T> {
    fn from(value: T) -> Self {
        Self::Value(value)
    }
}
impl<T: Serialize> Serialize for Patch<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Value(value) => value.serialize(serializer),
            Self::Null | Self::Omit => serializer.serialize_none(),
        }
    }
}
impl<'de, T: Deserialize<'de>> Deserialize<'de> for Patch<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Option::deserialize(deserializer).map(|value| value.map_or(Self::Null, Self::Value))
    }
}

include!("generated/etags.rs");
