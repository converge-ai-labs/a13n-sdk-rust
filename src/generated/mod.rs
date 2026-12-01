#![allow(unused_imports, non_snake_case)]
// Generated bindings need not follow handwritten style or optimization advice.
// Compiler diagnostics and correctness/suspicious lints remain enabled.
#![allow(clippy::style, clippy::complexity, clippy::perf, clippy::empty_docs)]

extern crate reqwest;
extern crate serde;
extern crate serde_json;
extern crate serde_repr;
extern crate url;

#[cfg(feature = "raw")]
pub mod apis;
pub mod models;

pub(crate) mod public_api;
#[cfg(feature = "raw")]
pub mod resources;
