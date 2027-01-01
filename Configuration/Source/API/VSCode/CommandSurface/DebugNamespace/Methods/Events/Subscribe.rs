//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::Subscribe: Register one `debug.<event>` subscription
//!
//! ## Contract
//!
//! - Register one `debug.<event>` subscription.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {

	/// Register one `debug.<event>` subscription.
	pub(in crate::API::VSCode::CommandSurface::DebugNamespace) fn Subscribe(
		&self,

		Event:&str,
	) -> Disposable {
		let Method = format!("debug.{}", Event);

		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"debugEvent",

			Event,

			"",

			&Method,

			"debug.unregisterEvent",

			"DebugNamespace",

			"subscribed to debug event",

			"unsubscribed from debug event",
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
