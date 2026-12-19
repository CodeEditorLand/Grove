//! # Grove::Library: Rust/WASM extension host for VS Code extensions
//!
//! ## What this is
//!
//! Grove runs VS Code extensions compiled to WebAssembly or native Rust in a
//! WASMtime sandbox alongside the Node.js Cocoon host, standalone or connected
//! to Mountain via gRPC; declares `Template`, `Assembly`, `Binary`, `Host`
//! (ExtensionHost, ExtensionManager, Activation), `WASM`, `Transport` (gRPC,
//! IPC, direct WASM), `API`, `Protocol`, `Services`, `Common`, `DevLog`; crate
//! attributes warn on `missing_docs`, deny `unsafe_code`, warn `clippy::all`.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own each
//!   subsystem.
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

pub mod Binary;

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

/// Initializes the Grove library.
///
/// Sets up logging and other global state. Should be called once at
/// application startup.
///
/// ## Errors
///
/// Returns an error if initialization fails (e.g., logger setup failure).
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
