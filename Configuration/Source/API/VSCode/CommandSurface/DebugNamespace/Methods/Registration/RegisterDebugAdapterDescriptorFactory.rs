//! # VSCode::CommandSurface::DebugNamespace::Methods::Registration::RegisterDebugAdapterDescriptorFactory: Register a debug adapter descriptor factory for `Type`
//!
//! ## Contract
//!
//! - Register a debug adapter descriptor factory for `Type`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Register a debug adapter descriptor factory for `Type`.
	pub fn RegisterDebugAdapterDescriptorFactory(
		&self,

		Type:&str,
	) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register_Type::Fn(
			&self.store,

			&self.transport,

			"debugAdapterDescriptorFactory",

			Type,

			"debug.registerDebugAdapterDescriptorFactory",

			"debug.unregisterDebugAdapterDescriptorFactory",

			"DebugNamespace",

			"registered debug adapter descriptor factory",

			"unregistered debug adapter descriptor factory",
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
