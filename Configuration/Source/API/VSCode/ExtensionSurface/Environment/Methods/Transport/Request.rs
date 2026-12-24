//! # VSCode::ExtensionSurface::Environment::Methods::Transport::Request: Send one request over the transport and parse its JSON reply
//!
//! ## Contract
//!
//! - Send one request over the transport and parse its JSON reply.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Send one request over the transport and parse its JSON reply.
	pub(in crate::API::VSCode::ExtensionSurface::Environment) async fn Request(
		&self,

		method:&str,

		parameters:serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		let Some(Transport) = &self.transport else {
			return Ok(None);
		};

		let Message =
			serde_json::json!({ "method": method, "parameters": parameters });

		let Bytes = serde_json::to_vec(&Message)
			.map_err(|e| format!("{} serialise: {}", method, e))?;

		let Response = Transport
			.send(&Bytes)
			.await
			.map_err(|e| format!("{} send: {}", method, e))?;

		let Value:serde_json::Value = serde_json::from_slice(&Response)
			.map_err(|e| format!("{} parse: {}", method, e))?;

		if Value.is_null() { Ok(None) } else { Ok(Some(Value)) }
	}
}
