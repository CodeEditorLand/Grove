//! # VSCode::WorkspaceSurface::WorkspaceFs::Methods::Support::Request: Send one request over the transport and parse its JSON reply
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
	pub(in crate::API::VSCode::WorkspaceSurface::WorkspaceFs) async fn Request(
		&self,

		method:&str,

		parameters:serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		let Some(Transport) = &self.transport else {
			return Err(format!("{} requires a transport", method));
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

use crate::API::VSCode::WorkspaceSurface::WorkspaceFs::Struct;

use std::sync::Arc;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
