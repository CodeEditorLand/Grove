//! # Host::Server::Methods::Service: tonic `GroveService` implementation
//!
//! ## Contract
//!
//! - Implements every RPC of `Proto/Grove.proto`'s `GroveService` over the live
//!   `ExtensionHost`: `load_extension`, `unload_extension`,
//!   `activate_extension`, `deactivate_extension`, `get_extension_status`,
//!   `list_extensions`, `extension_api_call`, `get_configuration`,
//!   `update_configuration`, `load_wasm_module`, `unload_wasm_module`,
//!   `health_check`.
//! - Lifecycle RPCs delegate to `ExtensionHost::{LoadExtension,
//!   UnloadExtension, activate, deactivate}`; status/list read
//!   `ExtensionManager`; `extension_api_call` dispatches through
//!   `Struct::CallExtensionAPI`; configuration RPCs read/write the adapter's
//!   map; WASM RPCs delegate to `Struct::{LoadWASMModule, UnloadWASMModule}`;
//!   `health_check` reports `state`/`stats` and the crate version.
//! - Missing required ids are `INVALID_ARGUMENT`; unknown extensions are
//!   `NOT_FOUND`; host operation errors are `INTERNAL`. RPCs whose wire
//!   response carries its own success flag return that flag instead of a status
//!   error.
//! - Activation, deactivation, failure, API call and configuration change
//!   publish the matching `ExtensionEvent`.
//!
//! ## Limits
//!
//! - `ActivateExtension.activation_events` and `context` are accepted but not
//!   used: the host activates an extension by id and the adapter does not
//!   synthesize an activation context.
//! - `UnloadWASMModule` requires the same `extension_id.id` key used by
//!   `LoadWASMModule` (or the returned module id when none was given).

#[tonic::async_trait]
impl GroveService for HostService {
	async fn load_extension(
		&self,

		request: tonic::Request<LoadExtensionRequest>,
	) -> std::result::Result<
		tonic::Response<LoadExtensionResponse>,
		tonic::Status,
	> {
		let request = request.into_inner();

		let manifest = request.manifest.unwrap_or_default();

		match self.server.LoadExtension(&manifest).await {
			Ok(id) => {
				let version = manifest
					.metadata
					.as_ref()
					.and_then(|metadata| metadata.identifier.as_ref())
					.map(|identifier| identifier.version.clone())
					.unwrap_or_default();

				dev_log!("grpc", "LoadExtension loaded {}", id);

				Ok(tonic::Response::new(LoadExtensionResponse {
					extension_id: Some(IdentifierOf(&id, &version)),

					message: format!("loaded {}", id),

					success: true,

					..Default::default()
				}))
			},

			Err(error) => {
				Ok(tonic::Response::new(LoadExtensionResponse {
					extension_id: None,

					message: error.to_string(),

					success: false,

					..Default::default()
				}))
			},
		}
	}

	async fn unload_extension(
		&self,

		request: tonic::Request<UnloadExtensionRequest>,
	) -> std::result::Result<tonic::Response<()>, tonic::Status> {
		let identifier = request.into_inner().extension_id.unwrap_or_default();

		let id = identifier.id.trim().to_string();

		if id.is_empty() {
			return Err(tonic::Status::invalid_argument(
				"UnloadExtension requires extension_id.id",
			));
		}

		self.server
			.host
			.UnloadExtension(&id)
			.await
			.map_err(|error| tonic::Status::internal(error.to_string()))?;

		self.server.configuration.write().await.remove(&id);

		self.server.modules.lock().await.remove(&id);

		self.server.Publish(
			EventType::Deactivated,
			Some(&IdentifierOf(&id, &identifier.version)),
			"",
			serde_json::json!({ "reason":"unloaded" }),
		);

		Ok(tonic::Response::new(()))
	}

	async fn activate_extension(
		&self,

		request: tonic::Request<ActivationRequest>,
	) -> std::result::Result<tonic::Response<ActivationResponse>, tonic::Status>
	{
		let request = request.into_inner();

		let identifier = request.extension_id.clone().unwrap_or_default();

		let id = identifier.id.trim().to_string();

		if id.is_empty() {
			return Err(tonic::Status::invalid_argument(
				"ActivateExtension requires extension_id.id",
			));
		}

		match self.server.host.activate(&id).await {
			Ok(result) => {
				self.server.Publish(
					if result.success {
						EventType::Activated
					} else {
						EventType::Error
					},
					Some(&IdentifierOf(&id, &identifier.version)),
					"",
					serde_json::json!({
						"error":result.error,
						"success":result.success,
						"timeMs":result.time_ms,
					}),
				);

				Ok(tonic::Response::new(ActivationResponse {
					activated: result.success,

					message: result.error.clone().unwrap_or_else(|| {
						format!("activated {}", result.extension_id)
					}),

					activation_time_ms: result.time_ms as i64,

					api_subscriptions: result.contributes.clone(),

					..Default::default()
				}))
			},

			Err(error) => {
				self.server.Publish(
					EventType::Error,
					Some(&IdentifierOf(&id, &identifier.version)),
					"",
					serde_json::json!({ "error":error.to_string() }),
				);

				Ok(tonic::Response::new(ActivationResponse {
					activated: false,

					message: error.to_string(),

					activation_time_ms: 0,

					api_subscriptions: Vec::new(),

					..Default::default()
				}))
			},
		}
	}

	async fn deactivate_extension(
		&self,

		request: tonic::Request<DeactivationRequest>,
	) -> std::result::Result<tonic::Response<()>, tonic::Status> {
		let identifier = request.into_inner().extension_id.unwrap_or_default();

		let id = identifier.id.trim().to_string();

		if id.is_empty() {
			return Err(tonic::Status::invalid_argument(
				"DeactivateExtension requires extension_id.id",
			));
		}

		self.server
			.host
			.deactivate(&id)
			.await
			.map_err(|error| tonic::Status::internal(error.to_string()))?;

		self.server.Publish(
			EventType::Deactivated,
			Some(&IdentifierOf(&id, &identifier.version)),
			"",
			serde_json::json!({}),
		);

		Ok(tonic::Response::new(()))
	}

	async fn get_extension_status(
		&self,

		request: tonic::Request<ExtensionStatusRequest>,
	) -> std::result::Result<
		tonic::Response<ExtensionStatusResponse>,
		tonic::Status,
	> {
		let identifier = request.into_inner().extension_id.unwrap_or_default();

		let id = identifier.id.trim().to_string();

		if id.is_empty() {
			return Err(tonic::Status::invalid_argument(
				"GetExtensionStatus requires extension_id.id",
			));
		}

		match self.server.host.ExtensionManager().GetExtension(&id).await {
			Some(info) => {
				Ok(tonic::Response::new(ExtensionStatusResponse {
					metadata: Some(MetadataOf(&info.Body)),

					status: Some(StatusOf(&info.Body)),

					..Default::default()
				}))
			},

			None => {
				Err(tonic::Status::not_found(format!(
					"extension not loaded: {}",
					id
				)))
			},
		}
	}

	async fn list_extensions(
		&self,

		_request: tonic::Request<ListExtensionsRequest>,
	) -> std::result::Result<
		tonic::Response<ListExtensionsResponse>,
		tonic::Status,
	> {
		let manager = self.server.host.ExtensionManager();

		let ids = manager.ListExtensions().await;

		let mut extensions = Vec::new();

		let mut statuses = Vec::new();

		for id in ids {
			if let Some(info) = manager.GetExtension(&id).await {
				extensions.push(ManifestOf(&info.Body));

				statuses.push(StatusOf(&info.Body));
			}
		}

		Ok(tonic::Response::new(ListExtensionsResponse {
			extensions,

			statuses,

			..Default::default()
		}))
	}

	async fn extension_api_call(
		&self,

		request: tonic::Request<ApiCallRequest>,
	) -> std::result::Result<tonic::Response<ApiCallResponse>, tonic::Status>
	{
		Ok(tonic::Response::new(
			self.server.CallExtensionAPI(request.into_inner()).await,
		))
	}

	async fn get_configuration(
		&self,

		request: tonic::Request<ConfigurationRequest>,
	) -> std::result::Result<
		tonic::Response<ConfigurationResponse>,
		tonic::Status,
	> {
		let request = request.into_inner();

		let identifier = request.extension_id.unwrap_or_default();

		let id = identifier.id.trim().to_string();

		if id.is_empty() {
			return Err(tonic::Status::invalid_argument(
				"GetConfiguration requires extension_id.id",
			));
		}

		Ok(tonic::Response::new(ConfigurationResponse {
			configuration: self
				.server
				.ReadConfiguration(&id, &request.keys)
				.await
				.into_iter()
				.collect(),

			..Default::default()
		}))
	}

	async fn update_configuration(
		&self,

		request: tonic::Request<UpdateConfigurationRequest>,
	) -> std::result::Result<tonic::Response<()>, tonic::Status> {
		let request = request.into_inner();

		let identifier = request.extension_id.unwrap_or_default();

		let id = identifier.id.trim().to_string();

		if id.is_empty() {
			return Err(tonic::Status::invalid_argument(
				"UpdateConfiguration requires extension_id.id",
			));
		}

		self.server
			.WriteConfiguration(
				&id,
				request.configuration.into_iter().collect(),
				request.merge,
			)
			.await;

		self.server.Publish(
			EventType::ConfigurationChanged,
			Some(&IdentifierOf(&id, &identifier.version)),
			"",
			serde_json::json!({}),
		);

		Ok(tonic::Response::new(()))
	}

	async fn load_wasm_module(
		&self,

		request: tonic::Request<WasmModuleRequest>,
	) -> std::result::Result<tonic::Response<WasmModuleResponse>, tonic::Status>
	{
		Ok(tonic::Response::new(
			self.server.LoadWASMModule(request.into_inner()).await,
		))
	}

	async fn unload_wasm_module(
		&self,

		request: tonic::Request<WasmModuleRequest>,
	) -> std::result::Result<tonic::Response<()>, tonic::Status> {
		let identifier = request.into_inner().extension_id.unwrap_or_default();

		let id = identifier.id.trim().to_string();

		if id.is_empty() {
			return Err(tonic::Status::invalid_argument(
				"UnloadWASMModule requires extension_id.id",
			));
		}

		match self.server.UnloadWASMModule(&id).await {
			Ok(true) => Ok(tonic::Response::new(())),

			Ok(false) => {
				Err(tonic::Status::not_found(format!(
					"no WASM module loaded for {}",
					id
				)))
			},

			Err(error) => Err(tonic::Status::internal(error.to_string())),
		}
	}

	async fn health_check(
		&self,

		_request: tonic::Request<()>,
	) -> std::result::Result<tonic::Response<HealthCheckResponse>, tonic::Status>
	{
		let state = self.server.host.state().await;

		let stats = self.server.host.stats().await;

		Ok(tonic::Response::new(HealthCheckResponse {
			extensions_active: stats.Body.active_extensions as i32,

			extensions_loaded: stats.Body.loaded_extensions as i32,

			healthy: matches!(
				state,
				HostState::Created | HostState::Ready | HostState::Running
			),

			status_message: format!("{:?}", state),

			uptime_seconds: stats.Body.uptime_seconds,

			version: env!("CARGO_PKG_VERSION").to_string(),

			..Default::default()
		}))
	}
}

use crate::{
	Host::{
		Extension::ExtensionHost::Contract::HostState::ContractHostState as HostState,
		Server::{
			HostService,
			Methods::Mapping::{
				IdentifierOf,
				ManifestOf,
				MetadataOf,
				StatusOf,
			},
		},
	},
	Transport::Channel::gRPCTransport::Generated::{
		ActivationRequest,
		ActivationResponse,
		ApiCallRequest,
		ApiCallResponse,
		ConfigurationRequest,
		ConfigurationResponse,
		DeactivationRequest,
		ExtensionStatusRequest,
		ExtensionStatusResponse,
		HealthCheckResponse,
		ListExtensionsRequest,
		ListExtensionsResponse,
		LoadExtensionRequest,
		LoadExtensionResponse,
		UnloadExtensionRequest,
		UpdateConfigurationRequest,
		WasmModuleRequest,
		WasmModuleResponse,
		extension_event::EventType,
		grove_service_server::GroveService,
	},
	dev_log,
};
