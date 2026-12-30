//! # VSCode::CommandSurface::DebugNamespace::Methods::Registration::RegisterDebugAdapterTrackerFactory: Register a debug adapter tracker factory for `Type`
//!
//! ## Contract
//!
//! - Register a debug adapter tracker factory for `Type`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Register a debug adapter tracker factory for `Type`.
	pub fn RegisterDebugAdapterTrackerFactory(&self, Type:&str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register_Type::Fn(
			&self.store,

			&self.transport,

			"debugAdapterTrackerFactory",

			Type,

			"debug.registerDebugAdapterTrackerFactory",

			"debug.unregisterDebugAdapterTrackerFactory",

			"DebugNamespace",

			"registered debug adapter tracker factory",

			"unregistered debug adapter tracker factory",
		)
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::DebugNamespace::Struct,
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
