//! # VSCode::CommandSurface::DebugNamespace::Methods::Registration::RegisterDebugAdapterDescriptorFactory: Register a debug adapter descriptor factory for `Type`
//!
//! ## Contract
//!
//! - Register a debug adapter descriptor factory for `Type`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
