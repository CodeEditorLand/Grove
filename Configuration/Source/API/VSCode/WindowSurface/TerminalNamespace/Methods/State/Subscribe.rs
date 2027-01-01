//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::State::Subscribe: Register one `terminal.<event>` subscription
//!
//! ## Contract
//!
//! - Register one `terminal.<event>` subscription.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceTerminalNamespace {

	/// Register one `terminal.<event>` subscription.
	pub(in crate::API::VSCode::WindowSurface::TerminalNamespace) fn Subscribe(
		&self,

		Event:&str,
	) -> Disposable {
		let Method = format!("terminal.{}", Event);

		crate::API::VSCode::Contract::Registration::Register::Fn(
			&self.store,

			&self.transport,

			"terminalEvent",

			Event,

			"",

			&Method,

			"terminal.unregisterEvent",

			"TerminalNamespace",

			"subscribed to terminal event",

			"unsubscribed from terminal event",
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
		WindowSurface::TerminalNamespace::WindowSurfaceTerminalNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
