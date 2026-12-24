//! # API::VSCode::ExtensionSurface::AuthenticationNamespace::Methods::State::Request: Send one `authentication:*` request and parse its JSON reply
//!
//! ## Contract
//!
//! - Send one `authentication:*` request and parse its JSON reply.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::AuthenticationNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Send one `authentication:*` request and parse its JSON reply.
	pub(in crate::API::VSCode::ExtensionSurface::AuthenticationNamespace) async fn Request(
		&self,

		Method:&str,

		Parameters:serde_json::Value,
	) -> Result<serde_json::Value, String> {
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

		serde_json::from_slice(&Response)
			.map_err(|e| format!("{} parse: {}", Method, e))
	}
}
