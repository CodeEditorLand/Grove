//! # VSCode::CommandSurface::DebugNamespace::Methods::Events::Subscribe: Register one `debug.<event>` subscription
//!
//! ## Contract
//!
//! - Register one `debug.<event>` subscription.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
		CommandSurface::DebugNamespace::Struct,
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
