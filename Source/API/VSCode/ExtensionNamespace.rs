//! # VSCode::ExtensionNamespace: the `vscode.extensions` surface
//!
//! ## What this is
//!
//! Lists the extensions the host knows about and looks one up by id.
//!
//! ## What it refuses
//!
//! - A claim of knowledge: with no registry behind it, `all` returns an empty
//!   list and `get_extension` returns `None`, so the namespace never pretends
//!   to know what is installed.

use crate::API::VSCode::Extension::Struct as Extension;

/// Extensions namespace
#[derive(Debug, Clone)]
pub struct ExtensionNamespace;

impl ExtensionNamespace {
	/// Create a new ExtensionNamespace instance
	pub fn new() -> Self { Self }

	/// Get all extensions
	pub fn all(&self) -> Vec<Extension> { Vec::new() }

	/// Get an extension by id
	pub fn get_extension(&self, _extension_id:String) -> Option<Extension> {
		None
	}
}
