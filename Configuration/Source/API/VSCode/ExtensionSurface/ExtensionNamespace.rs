//! # VSCode::ExtensionSurface::ExtensionNamespace: the `vscode.extensions` surface
//!
//! ## Contract
//!
//! - `Struct::new() -> Self`: builds a namespace with an empty registry.
//! - `Struct::NewWithTransport(<Transport>) -> Self`: the same, forwarding
//!   `extensions.onDidChange` subscriptions to Mountain.
//! - `Struct::Register(<Extension>)`: stores the extension by its `id`,
//!   replacing an existing row with the same id.
//! - `Struct::Unregister(<ID>) -> bool`: removes the extension and reports
//!   whether it was present.
//! - `Struct::all() -> Vec<Extension>`: returns every registered extension in
//!   id order.
//! - `Struct::GetExtension(<ExtensionID>) -> Option<Extension>`: returns the
//!   registered extension for that id, or `None`.
//! - `Struct::OnDidChange() -> Disposable`: registers a change listener,
//!   forwards `extensions.onDidChange` when a transport is wired, and forwards
//!   `extensions.unregisterOnDidChange` on disposal.
//! - `Struct::ActiveRegistrationCount() -> usize`: number of stored change
//!   listeners.
//!
//! ## Limits
//!
//! - Holds an in-memory registry only; nothing here discovers extensions or
//!   loads manifests - callers `Register` what they know.
//! - `GetExtension` matches the exact id string; it does not normalise case or
//!   resolve a missing publisher prefix.
//! - `OnDidChange` forwards the subscription only; it does not deliver change
//!   events back into the extension.

pub mod ActiveRegistrationCount;

pub mod All;

pub mod GetExtension;

pub mod New;

pub mod NewWithTransport;

pub mod OnDidChange;

pub mod Register;

pub mod Unregister;

/// Extensions namespace
#[derive(Debug, Clone)]
pub struct ExtensionSurfaceExtensionNamespace {
	/// Registered extensions keyed by id.
	pub(super) extensions: Arc<RwLock<BBTreeMap<String, Extension>>>,

	/// Active change-listener registrations.
	pub(super) store: Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding subscriptions.
	pub(super) transport: Option<Arc<Transport>>,
}

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;

use crate::{
	API::VSCode::{
		Contract::ProviderStore::ContractProviderStore as ProviderStore,
		ExtensionSurface::Extension::ExtensionSurfaceExtension as Extension,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
