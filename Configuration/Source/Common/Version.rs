//! # Common::Version: the crate version
//!
//! ## Contract
//!
//! - `Const: &str = env!("CARGO_PKG_VERSION")`: the Grove library version.
//!
//! ## Limits
//!
//! - A compile-time constant from Cargo metadata.

/// Grove library version (from `CARGO_PKG_VERSION`).
pub const Const: &str = env!("CARGO_PKG_VERSION");
