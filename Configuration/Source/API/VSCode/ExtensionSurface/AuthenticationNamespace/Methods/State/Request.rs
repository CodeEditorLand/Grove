//! # API::VSCode::ExtensionSurface::AuthenticationNamespace::Methods::State::Request: Send one `authentication:*` request and parse its JSON reply
//!
//! ## Contract
//!
//! - Send one `authentication:*` request and parse its JSON reply.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

		serde_json::from_slice(
			&Transport
				.send(
					&serde_json::to_vec(&serde_json::json!({
						"method": Method,
						"parameters": Parameters,
					}))
					.map_err(|e| format!("{} serialise: {}", Method, e))?,
				)
				.await
				.map_err(|e| format!("{} send: {}", Method, e))?,
		)
		.map_err(|e| format!("{} parse: {}", Method, e))
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
		},
		ExtensionSurface::AuthenticationNamespace::Struct,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
