//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Registration::RegisterTaskProvider: register a task provider for `Type`; returns a `Disposable` that removes the registration and forwards the unregistration
//!
//! ## Contract
//!
//! - register a task provider for `Type`; returns a `Disposable` that removes
//!   the registration and forwards the unregistration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceTasksNamespace {
	/// Register a task provider for `Type`; returns a `Disposable` that
	/// removes the registration and forwards the unregistration.
	pub fn RegisterTaskProvider(&self, Type: &str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register_Type::Fn(
			&self.store,
			&self.transport,
			"task",
			Type,
			"tasks.registerTaskProvider",
			"tasks.unregisterTaskProvider",
			"TasksNamespace",
			"registered task provider",
			"disposed task provider",
		)
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
		WorkspaceSurface::TasksNamespace::WorkspaceSurfaceTasksNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
