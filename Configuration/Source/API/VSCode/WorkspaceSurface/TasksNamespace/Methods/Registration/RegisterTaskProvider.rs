//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Registration::RegisterTaskProvider: Register a task provider for `Type`; returns a `Disposable` that
//!
//! ## Contract
//!
//! - Register a task provider for `Type`; returns a `Disposable` that.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Register a task provider for `Type`; returns a `Disposable` that
	/// removes the registration and forwards the unregistration.
	pub fn RegisterTaskProvider(&self, Type:&str) -> Disposable {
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

use crate::API::VSCode::WorkspaceSurface::TasksNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
