//! # VSCode::ExtensionNamespace: the `vscode.extensions` surface
//!
//! ## Contract
//!
//! - `all() -> Vec<Extension>`: returns an empty list; no extension registry is
//!   held.
//! - `GetExtension(<ExtensionId>) -> Option<Extension>`: returns `None` for any
//!   id.
//!
//! ## Limits
//!
//! - Holds no extension registry; it cannot report installed extensions or look
//!   one up.

use crate::API::VSCode::Extension::Struct as Extension;

/// Extensions namespace
#[derive(Debug, Clone)]
pub struct ExtensionNamespace;

impl ExtensionNamespace {
	/// Create a new ExtensionNamespace instance
	pub fn new() -> Self { Self }

	/// Get all extensions; always empty.
	pub fn all(&self) -> Vec<Extension> { Vec::new() }

	/// Get an extension by id; always `None`.
	pub fn GetExtension(&self, _extension_id:String) -> Option<Extension> {
		None
	}
}
