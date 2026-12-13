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

/// Prefer anyOf branches that retain the input's fields, including fields on
/// objects nested inside pages/lists. On equally informative matches, retain
/// the contract's published branch order (e.g. for an empty page).
pub(crate) fn match_union_branch<T: serde::de::DeserializeOwned + serde::Serialize, U>(
    wire: &serde_json::Value,
    best: &mut Option<(usize, U)>,
    branch: impl FnOnce(T) -> U,
) -> Option<U> {
    fn lost(input: &serde_json::Value, output: &serde_json::Value) -> usize {
        use serde_json::Value;
        match (input, output) {
            (Value::Object(input), Value::Object(output)) => input
                .iter()
                .map(|(key, value)| output.get(key).map_or(1, |out| lost(value, out)))
                .sum(),
            (Value::Array(input), Value::Array(output)) => {
                input.len().abs_diff(output.len())
                    + input
                        .iter()
                        .zip(output)
                        .map(|(a, b)| lost(a, b))
                        .sum::<usize>()
            }
            // A number's lexical representation may change when parsed as f64;
            // branch dispatch compares represented fields, not numeric formatting.
            _ => 0,
        }
    }

    let value = T::deserialize(wire).ok()?;
    let loss = if wire.is_object() || wire.is_array() {
        lost(wire, &serde_json::to_value(&value).ok()?)
    } else {
        0
    };
    if loss == 0 {
        return Some(branch(value));
    }
    if best.as_ref().is_none_or(|(previous, _)| loss < *previous) {
        *best = Some((loss, branch(value)));
    }
    None
}

impl crate::generated::models::RunEnvironment {
    /// Reserve a fresh primary environment based on the specified template.
    pub fn fresh(template_id: impl Into<String>) -> Self {
        use crate::generated::models::{FreshRunEnvironment, fresh_run_environment::Mode};
        Self::Fresh(Box::new(FreshRunEnvironment::new(
            Mode::Fresh,
            template_id.into(),
        )))
    }

    /// Select an existing environment as this run's primary environment.
    pub fn existing(environment_id: impl Into<String>) -> Self {
        use crate::generated::models::{ExistingRunEnvironment, existing_run_environment::Mode};
        Self::Existing(Box::new(ExistingRunEnvironment::new(
            environment_id.into(),
            Mode::Existing,
        )))
    }

    /// Explicitly run without a primary environment.
    pub fn none() -> Self {
        use crate::generated::models::{NoPrimaryEnvironment, no_primary_environment::Mode};
        Self::None(Box::new(NoPrimaryEnvironment::new(Mode::None)))
    }
}
