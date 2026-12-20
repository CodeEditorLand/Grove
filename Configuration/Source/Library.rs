//! # Library: Grove extension host library root
//!
//! ## Contract
//!
//! - Crate root: declares `Template`, `Assembly`, `Binary`, `API`, `Common`,
//!   `Services`, `DevLog`, `Host`, `Protocol`, `Transport` and `WASM`, and
//!   defines `Struct`, `Version` and `init`.
//! - `Struct::new() -> Self`: embeds `CARGO_PKG_VERSION` and
//!   `VERGEN_BUILD_TIMESTAMP`.
//! - `init() -> Result<()>`: logs the version and returns `Ok(())`; it never
//!   fails.
//! - `MUST` deny `unsafe_code` and warn on `missing_docs` and `clippy::all`.
//!
//! ## Limits
//!
//! - `init` does not configure logging or other global state despite its name;
//!   it only emits one `dev_log!` line.
//! - The crate attributes allow non-snake-case, non-camel-case and unused items
//!   crate-wide for the PascalCase house style.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]
#![warn(missing_docs)]
#![deny(unsafe_code)]
#![warn(clippy::all)]

// Public module declarations
#[macro_use]
pub mod Template;

pub mod Assembly;

/// The product-plane boundary gate.
pub mod Boundary;

pub mod Binary;

/// The parser tree and the dispatch.
pub mod CLI;

/// VS Code-compatible API facade and shared API value types.
pub mod API;

/// Shared errors, traits, configuration constants and utilities.
pub mod Common;

/// Host services such as configuration management.
pub mod Services;

pub mod DevLog;

pub mod Host;

pub mod Protocol;

pub mod Transport;

#[cfg(feature = "wasm")]
pub mod WASM;

/// Library version string (from `CARGO_PKG_VERSION`).
const Version:&str = env!("CARGO_PKG_VERSION");

/// Grove library metadata.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Library version string.
	pub version:&'static str,

	/// Build timestamp (embedded at compile time via
	/// `VERGEN_BUILD_TIMESTAMP`).
	#[allow(dead_code)]
	build_timestamp:String,
}

impl Struct {
	/// Creates a new `Struct` with the current build information.
	pub fn new() -> Self {
		Self {
			build_timestamp:env!("VERGEN_BUILD_TIMESTAMP").to_string(),

			version:Version,
		}
	}

	/// Returns the Grove library version string.
	pub fn version(&self) -> &'static str { self.version }
}

impl Default for Struct {
	fn default() -> Self { Self::new() }
}

/// Logs the Grove version and returns `Ok(())`.
///
/// The function performs no setup beyond one `dev_log!` line and never
/// returns an error.
pub fn init() -> anyhow::Result<()> {
	use crate::dev_log;

	dev_log!("grove", "Grove v{} initialized", Version);

	Ok(())
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn test_version() {
		assert!(!Version.is_empty());

		assert!(Version.contains('.'));
	}

	#[test]
	fn test_grove_info() {
		let info = Struct::new();

		assert_eq!(info.version(), Version);
	}
}
