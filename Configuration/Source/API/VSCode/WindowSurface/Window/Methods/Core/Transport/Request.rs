//! # VSCode::WindowSurface::Window::Methods::Core::Transport::Request: Send one request over the transport and parse its JSON reply
//!
//! ## Contract
//!
//! - Send one request over the transport and parse its JSON reply.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Send one request over the transport and parse its JSON reply.
	///
	/// Without a transport this returns `Ok(None)` so callers keep their
	/// previous "no UI round-trip" behaviour.
	pub(in crate::API::VSCode::WindowSurface::Window) async fn Request(
		&self,

		method:&str,

		parameters:serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		let Some(t) = &self.transport else {
			return Ok(None);
		};

		let msg =
			serde_json::json!({ "method": method, "parameters": parameters });

		let bytes = serde_json::to_vec(&msg)
			.map_err(|e| format!("{} serialise: {}", method, e))?;

		let response = t
			.send(&bytes)
			.await
			.map_err(|e| format!("{} send: {}", method, e))?;

		let value:serde_json::Value = serde_json::from_slice(&response)
			.map_err(|e| format!("{} parse: {}", method, e))?;

		if value.is_null() { Ok(None) } else { Ok(Some(value)) }
	}
}

use crate::API::VSCode::WindowSurface::Window::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::Transport::Strategy::Transport::Enum as Transport;
use crate::API::VSCode::{
	Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore, Registration},
	WindowSurface::{
		OutputChannel::Struct as OutputChannel,
		TerminalNamespace::Struct as TerminalNamespace,
		WebviewNamespace::Struct as WebviewNamespace,
	},
};
