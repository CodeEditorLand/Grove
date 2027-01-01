//! # API::VSCode::WindowSurface::TerminalNamespace: the TerminalNamespace API surface
//!
//! ## Contract
//!
//! - `WindowSurfaceTerminalNamespace`: the namespace state; each method has its
//!   own leaf under `Methods`.
//! - `Methods`: the namespace methods grouped by category.
//! - `Clone`/`Debug`/`Default`: the trait impls when present.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.

pub mod Clone;

pub mod Default;

pub mod Methods;

#[cfg(test)]
mod Test;

/// Terminal namespace - the `vscode.window.createTerminal` surface.
#[derive(Debug)]
pub struct WindowSurfaceTerminalNamespace {
	/// Active terminal registrations.
	store: Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport: Option<Arc<Transport>>,

	/// Locally tracked terminals created through this namespace.
	terminals: Arc<RwLock<Vec<serde_json::Value>>>,
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::Contract::{
		Disposable::ContractDisposable as Disposable,
		ProviderStore::ContractProviderStore as ProviderStore,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
