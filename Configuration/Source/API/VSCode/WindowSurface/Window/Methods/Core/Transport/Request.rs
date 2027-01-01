//! # VSCode::WindowSurface::Window::Methods::Core::Transport::Request: Send one request over the transport and parse its JSON reply
//!
//! ## Contract
//!
//! - Send one request over the transport and parse its JSON reply.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WindowSurfaceWindow {
	/// Send one request over the transport and parse its JSON reply.
	///
	/// Without a transport this returns `Ok(None)` so callers keep their
	/// previous "no UI round-trip" behaviour.
	pub(in crate::API::VSCode::WindowSurface::Window) async fn Request(
		&self,

		method: &str,

		parameters: serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		let Some(t) = &self.transport else {
			return Ok(None);
		};

		let msg =
			serde_json::json!({ "method": method, "parameters": parameters });

		let bytes = G!((serde_json::to_vec(&msg)) |> Spanned("{} serialise: {}", method))?;

		let response = G!((t
			.send(&bytes)
			.await) |> Spanned("{} send: {}", method))?;

		let value: serde_json::Value = G!((serde_json::from_slice(&response)) |> Spanned("{} parse: {}", method))?;

		if value.is_null() { Ok(None) } else { Ok(Some(value)) }
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WindowSurface::{
			OutputChannel::WindowSurfaceOutputChannel as OutputChannel,
			TerminalNamespace::WindowSurfaceTerminalNamespace as TerminalNamespace,
			WebviewNamespace::WindowSurfaceWebviewNamespace as WebviewNamespace,
			Window::WindowSurfaceWindow,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
};
