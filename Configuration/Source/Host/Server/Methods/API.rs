//! # Host::Server::Methods::API: API-call and configuration bridge helpers
//!
//! ## Contract
//!
//! - `Struct::CallExtensionAPI(<ApiCallRequest>) -> ApiCallResponse`: decodes
//!   `arguments` with `Mapping::ArgumentsOf`, dispatches through
//!   `ExtensionHost::CallAPI`, serializes `data` as JSON into `response_data`,
//!   echoes the correlation id, and publishes an `API_CALL` event.
//! - `Struct::ReadConfiguration(<id>, <keys>) -> BBTreeMap<String, String>`:
//!   stored per-extension map, filtered to `keys` when non-empty.
//! - `Struct::WriteConfiguration(<id>, <values>, <merge>)`: merge into or
//!   replace the stored per-extension map.
//!
//! ## Limits
//!
//! - Configuration is held in memory only; it is not persisted across restarts
//!   and is not forwarded to the host's `HostConfig`.
//! - A bridge `Err` becomes a `success = false` response, matching the wire
//!   message's own failure fields.

impl HostServer {
	/// Dispatch one wire `ExtensionAPICall` through the host's API bridge.
	pub(in crate::Host::Server) async fn CallExtensionAPI(
		&self,

		request: ApiCallRequest,
	) -> ApiCallResponse {
		let extension_id = request
			.extension_id
			.as_ref()
			.map(|identifier| identifier.id.clone())
			.unwrap_or_default();

		match self
			.host
			.CallAPI(APICallRequest {
				api_method: request.api_method.clone(),

				arguments: ArgumentsOf(&request.arguments),

				correlation_id: if request.correlation_id.is_empty() {
					None
				} else {
					Some(request.correlation_id.clone())
				},

				extension_id,
			})
			.await
		{
			Ok(response) => {
				let correlation_id = response
					.correlation_id
					.clone()
					.unwrap_or_else(|| request.correlation_id.clone());

				let response_data = response
					.data
					.as_ref()
					.map(|data| serde_json::to_vec(data).unwrap_or_default())
					.unwrap_or_default();

				self.Publish(
					EventType::ApiCall,
					request.extension_id.as_ref(),
					&correlation_id,
					serde_json::json!({
						"method":request.api_method,
						"success":response.success,
					}),
				);

				ApiCallResponse {
					correlation_id,

					error_message: response.error.unwrap_or_default(),

					response_data,

					success: response.success,

					..Default::default()
				}
			},

			Err(error) => {
				ApiCallResponse {
					correlation_id: request.correlation_id.clone(),

					error_message: error.to_string(),

					response_data: Vec::new(),

					success: false,

					..Default::default()
				}
			},
		}
	}

	/// Read the stored configuration for one extension, optionally filtered.
	pub(in crate::Host::Server) async fn ReadConfiguration(
		&self,

		extension_id: &str,

		keys: &[String],
	) -> BBTreeMap<String, String> {
		let stored = self.configuration.read().await;

		let configuration =
			stored.get(extension_id).cloned().unwrap_or_default();

		if keys.is_empty() {
			return configuration;
		}

		configuration
			.into_iter()
			.filter(|(key, _)| keys.iter().any(|wanted| wanted == key))
			.collect()
	}

	/// Merge or replace the stored configuration for one extension.
	pub(in crate::Host::Server) async fn WriteConfiguration(
		&self,

		extension_id: &str,

		values: BBTreeMap<String, String>,

		merge: bool,
	) {
		let mut stored = self.configuration.write().await;

		let entry = stored.entry(extension_id.to_string()).or_default();

		if merge {
			for (key, value) in values {
				entry.insert(key, value);
			}
		} else {
			*entry = values;
		}
	}
}

use bbtree::unsync::BBTreeMap;

use crate::{
	Host::{
		Runtime::APIBridge::Contract::APICallRequest::ContractAPICallRequest as APICallRequest,
		Server::{HostServer, Methods::Mapping::ArgumentsOf},
	},
	Transport::Channel::gRPCTransport::Generated::{
		ApiCallRequest,
		ApiCallResponse,
		extension_event::EventType,
	},
};
