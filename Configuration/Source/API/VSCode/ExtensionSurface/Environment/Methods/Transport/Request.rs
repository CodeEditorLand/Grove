//! # VSCode::ExtensionSurface::Environment::Methods::Transport::Request: Send one request over the transport and parse its JSON reply
//!
//! ## Contract
//!
//! - Send one request over the transport and parse its JSON reply.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionSurfaceEnvironment {
	/// Send one request over the transport and parse its JSON reply.
	pub(in crate::API::VSCode::ExtensionSurface::Environment) async fn Request(
		&self,

		method: &str,

		parameters: serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		let Some(Transport) = &self.transport else {
			return Ok(None);
		};

		let Message =
			serde_json::json!({ "method": method, "parameters": parameters });

		let Bytes = G!((serde_json::to_vec(&Message)) |> Spanned("{} serialise: {}", method))?;

		let Response = G!((Transport
			.send(&Bytes)
			.await) |> Spanned("{} send: {}", method))?;

		let Value: serde_json::Value = G!((serde_json::from_slice(&Response)) |> Spanned("{} parse: {}", method))?;

		if Value.is_null() { Ok(None) } else { Ok(Some(Value)) }
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::ExtensionSurfaceEnvironment,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
