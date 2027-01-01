//! # API::VSCode::WorkspaceSurface::TasksNamespace: the TasksNamespace API surface
//!
//! ## Contract
//!
//! - `WorkspaceSurfaceTasksNamespace`: the namespace state; each method has its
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

/// Tasks namespace - the `vscode.tasks` surface.
#[derive(Debug)]
pub struct WorkspaceSurfaceTasksNamespace {
	/// Active task provider registrations.
	store: Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport: Option<Arc<Transport>>,

	/// Locally tracked task executions started through this namespace.
	executions: Arc<RwLock<Vec<serde_json::Value>>>,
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
