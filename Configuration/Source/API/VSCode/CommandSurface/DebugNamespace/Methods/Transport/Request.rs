//! # VSCode::CommandSurface::DebugNamespace::Methods::Transport::Request: Send one `debug:*` request and parse its JSON reply
//!
//! ## Contract
//!
//! - Send one `debug:*` request and parse its JSON reply.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceDebugNamespace {
	/// Send one `debug:*` request and parse its JSON reply.
	pub(in crate::API::VSCode::CommandSurface::DebugNamespace) async fn Request(
		&self,

		Method: &str,

		Parameters: serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		let Some(Transport) = &self.transport else {
			return Err(format!("{} requires a transport", Method));
		};

		let Message = serde_json::json!({
			"method": Method,
			"parameters": Parameters,
		});

		let Bytes = G!((serde_json::to_vec(&Message)) |> Spanned("{} serialise: {}", Method))?;

		let Response = G!((Transport
			.send(&Bytes)
			.await) |> Spanned("{} send: {}", Method))?;

		let Value: serde_json::Value = G!((serde_json::from_slice(&Response)) |> Spanned("{} parse: {}", Method))?;

		if Value.is_null() { Ok(None) } else { Ok(Some(Value)) }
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
