//! # API::VSCode::LanguageSurface::SCMNamespace: the SCMNamespace API surface
//!
//! ## Contract
//!
//! - `LanguageSurfaceSCMNamespace`: the namespace state; each method has its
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

/// SCM namespace - the `vscode.scm` surface.
#[derive(Debug)]
pub struct LanguageSurfaceSCMNamespace {
	/// Active source-control registrations.
	store: Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport: Option<Arc<Transport>>,
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::Contract::{
		Disposable::ContractDisposable as Disposable,
		ProviderStore::ContractProviderStore as ProviderStore,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
