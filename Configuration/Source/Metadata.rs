//! # Library::Metadata: Grove library metadata
//!
//! ## Contract
//!
//! - `GroveMetadata`: `version` and `build_timestamp` metadata.
//! - `Struct::new() -> Self`: embeds `CARGO_PKG_VERSION` and
//!   `VERGEN_BUILD_TIMESTAMP`.
//! - `Struct::version(&self) -> &'static str`: returns the version string.
//! - `Default`: delegates to `new()`.
//!
//! ## Limits
//!
//! - The build timestamp is embedded at compile time; it is not refreshed.

pub mod Default;

pub mod New;

pub mod Version;

/// Grove library metadata.
#[derive(Debug, Clone)]
pub struct GroveMetadata {

	/// Library version string.
	pub version: &'static str,

	/// Build timestamp (embedded at compile time via
	/// `VERGEN_BUILD_TIMESTAMP`).
	#[allow(dead_code)]
	build_timestamp: String,
}
