//! # VSCode::ExtensionSurface::Extension: one extension as the API presents it
//!
//! ## Contract
//!
//! - `ExtensionSurfaceExtension`: extension record with `id`
//!   (`publisher.name`), `extension_path`, `is_active` and `package_json`,
//!   serialized as `id`, `extensionPath`, `isActive` and `packageJSON`.
//! - `MUST` serialize `is_active` as `isActive` (mechanism: `#[serde(rename =
//!   "isActive", alias = "is_active")]`).
//!
//! ## Limits
//!
//! - Does not resolve or verify that `extension_path` is absolute or exists,
//!   and does not interpret `package_json`.

/// An extension record: canonical id, extension directory path, active flag
/// and parsed `package.json` object.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtensionSurfaceExtension {
	/// The canonical extension identifier in the form of `publisher.name`
	pub id: String,

	/// The absolute file path of the directory containing the extension
	#[serde(rename = "extensionPath")]
	pub extension_path: String,

	/// `true` if the extension is enabled
	#[serde(rename = "isActive", alias = "is_active")]
	pub is_active: bool,

	/// The package.json object of the extension
	#[serde(rename = "packageJSON")]
	pub package_json: serde_json::Value,
}

use serde::{Deserialize, Serialize};
