//! # VSCode::ExtensionNamespace: the `vscode.extensions` surface
//!
//! ## Contract
//!
//! - `new() -> Self`: builds a namespace with an empty registry.
//! - `Register(<Extension>)`: stores the extension by its `id`, replacing an
//!   existing row with the same id.
//! - `Unregister(<Id>) -> bool`: removes the extension and reports whether it
//!   was present.
//! - `all() -> Vec<Extension>`: returns every registered extension in id order.
//! - `GetExtension(<ExtensionId>) -> Option<Extension>`: returns the registered
//!   extension for that id, or `None`.
//!
//! ## Limits
//!
//! - Holds an in-memory registry only; nothing here discovers extensions or
//!   loads manifests - callers `Register` what they know.
//! - `GetExtension` matches the exact id string; it does not normalise case or
//!   resolve a missing publisher prefix.

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;

use crate::API::VSCode::Extension::Struct as Extension;

/// Extensions namespace
#[derive(Debug, Clone)]
pub struct ExtensionNamespace {
	/// Registered extensions keyed by id.
	extensions:Arc<RwLock<BBTreeMap<String, Extension>>>,
}

impl ExtensionNamespace {
	/// Create a new ExtensionNamespace instance
	pub fn new() -> Self {
		Self {
			extensions:Arc::new(RwLock::new(BBTreeMap::new())),
		}
	}

	/// Register (or replace) an extension by its id.
	pub fn Register(&self, extension:Extension) {
		if let Ok(mut Map) = self.extensions.write() {
			let _ = Map.insert(extension.id.clone(), extension);
		}
	}

	/// Remove an extension by id; reports whether it was present.
	pub fn Unregister(&self, extension_id:&str) -> bool {
		self.extensions
			.write()
			.map(|mut Map| Map.remove(extension_id).is_some())
			.unwrap_or(false)
	}

	/// Get all registered extensions, in id order.
	pub fn all(&self) -> Vec<Extension> {
		self.extensions
			.read()
			.map(|Map| Map.values().cloned().collect())
			.unwrap_or_default()
	}

	/// Get an extension by id.
	pub fn GetExtension(&self, extension_id:String) -> Option<Extension> {
		self.extensions
			.read()
			.ok()
			.and_then(|Map| Map.get(&extension_id).cloned())
	}
}
