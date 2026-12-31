//! # Library::Version: the crate version string
//!
//! ## Contract
//!
//! - `Const: &str = env!("CARGO_PKG_VERSION")`: the library version string.
//!
//! ## Limits
//!
//! - A compile-time constant from Cargo metadata; it does not reflect a runtime
//!   upgrade.

/// Library version string (from `CARGO_PKG_VERSION`).
pub(crate) const Const: &str = env!("CARGO_PKG_VERSION");
