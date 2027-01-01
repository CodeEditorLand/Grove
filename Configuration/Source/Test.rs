//! # Library::Test: the crate-root metadata tests
//!
//! ## Contract
//!
//! - Covers `Version::Const` and `Metadata::GroveMetadata::new().version()`.
//! - Leaves: `TestVersion`, `TestGroveInfo`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Does not call `Init::Fn`.

/// The crate version constant is a dotted version string.
mod TestVersion;

/// Metadata reports the crate version.
mod TestGroveInfo;
