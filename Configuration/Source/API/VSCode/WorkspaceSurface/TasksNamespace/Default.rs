//! # API::VSCode::WorkspaceSurface::TasksNamespace::Default: default namespace
//!
//! ## Contract
//!
//! - default namespace.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Default for WorkspaceSurfaceTasksNamespace {

	fn default() -> Self { Self::new() }
}

use std::sync::{Arc, RwLock};

use serde_json;

use super::WorkspaceSurfaceTasksNamespace;

use crate::{
	API::VSCode::Contract::{
		Disposable::ContractDisposable as Disposable,
		ProviderStore::ContractProviderStore as ProviderStore,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
