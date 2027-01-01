//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Default: default namespace
//!
//! ## Contract
//!
//! - default namespace.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Default for WorkspaceSurfaceNotebooksNamespace {

	fn default() -> Self { Self::new() }
}

use std::sync::Arc;

use serde_json;

use super::WorkspaceSurfaceNotebooksNamespace;

use crate::{
	API::VSCode::Contract::{
		Disposable::ContractDisposable as Disposable,
		ProviderStore::ContractProviderStore as ProviderStore,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
