//! # VSCode::ExtensionNamespace: the `vscode.extensions` surface
//!
//! ## Contract
//!
//! - `new() -> Self`: builds a namespace with an empty registry.
//! - `NewWithTransport(<Transport>) -> Self`: the same, forwarding
//!   `extensions.onDidChange` subscriptions to Mountain.
//! - `Register(<Extension>)`: stores the extension by its `id`, replacing an
//!   existing row with the same id.
//! - `Unregister(<ID>) -> bool`: removes the extension and reports whether it
//!   was present.
//! - `all() -> Vec<Extension>`: returns every registered extension in id order.
//! - `GetExtension(<ExtensionID>) -> Option<Extension>`: returns the registered
//!   extension for that id, or `None`.
//! - `OnDidChange() -> Disposable`: registers a change listener, forwards
//!   `extensions.onDidChange` when a transport is wired, and forwards
//!   `extensions.unregisterOnDidChange` on disposal.
//! - `ActiveRegistrationCount() -> usize`: number of stored change listeners.
//!
//! ## Limits
//!
//! - Holds an in-memory registry only; nothing here discovers extensions or
//!   loads manifests - callers `Register` what they know.
//! - `GetExtension` matches the exact id string; it does not normalise case or
//!   resolve a missing publisher prefix.
//! - `OnDidChange` forwards the subscription only; it does not deliver change
//!   events back into the extension.

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;

use crate::{
	API::VSCode::{
		Disposable::Disposable,
		Extension::Struct as Extension,
		ProviderStore::ProviderStore,
	},
	Transport::Strategy::Transport,
};

/// Extensions namespace
#[derive(Debug, Clone)]
pub struct ExtensionNamespace {

	/// Registered extensions keyed by id.
	extensions:Arc<RwLock<BBTreeMap<String, Extension>>>,

	/// Active change-listener registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding subscriptions.
	transport:Option<Arc<Transport>>,
}

impl ExtensionNamespace {

	/// Create a new ExtensionNamespace instance
	pub fn new() -> Self {
		Self {
			extensions:Arc::new(RwLock::new(BBTreeMap::new())),

			store:Arc::new(ProviderStore::default()),

			transport:None,
		}
	}

	/// Create an ExtensionNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			extensions:Arc::new(RwLock::new(BBTreeMap::new())),

			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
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

	/// Subscribe to extension changes; the returned `Disposable` unregisters
	/// the listener and forwards the unregistration when wired.
	pub fn OnDidChange(&self) -> Disposable {
		super::Registration::Register(
			&self.store,

			&self.transport,

			"extensions",

			"onDidChange",

			"",

			"extensions.onDidChange",

			"extensions.unregisterOnDidChange",

			"ExtensionNamespace",

			"registered extension change listener",

			"unregistered extension change listener",
		)
	}

	/// Number of active change-listener registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }
}
