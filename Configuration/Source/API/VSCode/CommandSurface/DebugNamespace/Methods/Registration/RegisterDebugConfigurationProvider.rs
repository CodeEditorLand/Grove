//! # VSCode::CommandSurface::DebugNamespace::Methods::Registration::RegisterDebugConfigurationProvider: Register a debug configuration provider for `Type`; returns a `Disposable` that removes the registration and forwards the unregistration
//!
//! ## Contract
//!
//! - Register a debug configuration provider for `Type`; returns a `Disposable` that removes the registration and forwards the unregistration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};

impl Struct {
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
