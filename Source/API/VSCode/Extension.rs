//! # VSCode::Extension: one extension as the API presents it
//!
//! ## What this is
//!
//! The record an extension sees for another extension: its `publisher.name` id,
//! the absolute path of its directory, whether it is active, and its
//! `package.json` object.
//!
//! ## What it refuses
//!
//! - A path without a root: `extension_path` is the absolute directory, so a
//!   caller never has to join it against a working directory that may differ.
//! - An untyped manifest: `package_json` keeps the parsed object rather than a
//!   flattened subset, so a field this API does not model is still reachable.

use serde::{Deserialize, Serialize};

/// Extension representation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Extension {
	/// The canonical extension identifier in the form of `publisher.name`
	pub id:String,

	/// The absolute file path of the directory containing the extension
	#[serde(rename = "extensionPath")]
	pub extension_path:String,

	/// `true` if the extension is enabled
	pub is_active:bool,

	/// The package.json object of the extension
	#[serde(rename = "packageJSON")]
	pub package_json:serde_json::Value,
}
