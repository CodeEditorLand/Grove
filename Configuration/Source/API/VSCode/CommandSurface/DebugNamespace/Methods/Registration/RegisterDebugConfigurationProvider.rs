//! # VSCode::CommandSurface::DebugNamespace::Methods::Registration::RegisterDebugConfigurationProvider: Register a debug configuration provider for `Type`; returns a `Disposable` that removes the registration and forwards the unregistration
//!
//! ## Contract
//!
//! - Register a debug configuration provider for `Type`; returns a `Disposable`
//!   that removes the registration and forwards the unregistration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Register a debug configuration provider for `Type`; returns a
	/// `Disposable` that removes the registration and forwards the
	/// unregistration.
	pub fn RegisterDebugConfigurationProvider(&self, Type:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register_Type::Fn(
			&self.store,

			&self.transport,

			"debug",

			Type,

			"debug.registerDebugConfigurationProvider",

			"debug.unregisterDebugConfigurationProvider",

			"DebugNamespace",

			"registered debug provider",

			"disposed debug provider",
		)
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::DebugNamespace::CommandSurfaceDebugNamespace,
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
