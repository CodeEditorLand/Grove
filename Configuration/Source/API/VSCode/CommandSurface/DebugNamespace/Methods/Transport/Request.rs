//! # VSCode::CommandSurface::DebugNamespace::Methods::Transport::Request: Send one `debug:*` request and parse its JSON reply
//!
//! ## Contract
//!
//! - Send one `debug:*` request and parse its JSON reply.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Send one `debug:*` request and parse its JSON reply.
	pub(in crate::API::VSCode::CommandSurface::DebugNamespace) async fn Request(
		&self,

		Method:&str,

		Parameters:serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		let Some(Transport) = &self.transport else {
			return Err(format!("{} requires a transport", Method));
		};

		let Message = serde_json::json!({
			"method": Method,
			"parameters": Parameters,
		});

		let Bytes = serde_json::to_vec(&Message)
			.map_err(|e| format!("{} serialise: {}", Method, e))?;

		let Response = Transport
			.send(&Bytes)
			.await
			.map_err(|e| format!("{} send: {}", Method, e))?;

		let Value:serde_json::Value = serde_json::from_slice(&Response)
			.map_err(|e| format!("{} parse: {}", Method, e))?;

		if Value.is_null() { Ok(None) } else { Ok(Some(Value)) }
	}
}

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
