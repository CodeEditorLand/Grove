//! # Host::ExtensionHost: the extension host controller
//!
//! ## Contract
//!
//! - `ExtensionHostImpl::new(<Transport>) -> Result<Self>` and
//!   `WithConfig(<Transport>, <Config>) -> Result<Self>`: build a host around
//!   `WASMConfig::default()`; `WithRuntime` accepts an already-built runtime
//!   whose limits are used unchanged.
//! - `WithRuntime` connects the transport before constructing the manager and
//!   engine; a connection failure returns `Err` with context.
//! - `LoadExtension(<Path>) -> Result<String>`: delegates to `ExtensionManager`
//!   and sets state to `Ready`.
//! - `activate(<ExtensionID>) -> Result<ActivationResult>`: returns the
//!   engine's result; on success adds the id to `active_extensions` and sets
//!   state to `Running`; an engine error returns `Err` with context.
//! - `deactivate(<ExtensionID>) -> Result<()>`: deactivates through the
//!   activation engine, removes the id from `active_extensions`, and purges
//!   the API bridge's event subscriptions, provider registrations, command
//!   registrations and retained handles for that extension (disposing the
//!   handles).
//! - `ActivateAll() -> Result<ActivationReport>`: attempts every loaded
//!   extension, recording successes in `activated` and failures in `failed`.
//! - `shutdown() -> Result<()>`: moves through `ShuttingDown` to `Terminated`,
//!   logging but not propagating deactivation, transport-close and
//!   runtime-shutdown errors.
//! - `CallAPI(<APICallRequest>) -> Result<APICallResponse>`: dispatches one VS
//!   Code API call through the host's `APIBridgeImpl`; `APIBridge()` exposes
//!   the bridge. The bridge shares the host transport, so built-ins such as
//!   `workspace.fs.*` and `env.clipboard.*` round-trip to Mountain. After a
//!   successful `workspace.fs.createDirectory`/`writeFile`/`delete`/`rename`/
//!   `copy`, the host emits the matching `workspace.onDidCreateFiles` /
//!   `onDidDeleteFiles` / `onDidRenameFiles` event to subscribed extensions.
//! - `DispatchEvent(<Event>, <Payload>) -> Vec<EventDispatchResult>`: delivers
//!   a host event to every active WASM guest's `on_event` export through the
//!   activation engine's live-guest dispatcher.
//! - `EmitEvent(<Event>, <Payload>) -> Vec<EventDispatchResult>`: delivers an
//!   event to the extensions that subscribed through the API bridge.
//! - `InvokeProviderCallback(<Provider>, <Id>, <Callback>, <Args>) ->
//!   Result<Option<Value>>`: routes a provider callback to the registering
//!   extension's guest through the API bridge's registration table.
//! - `DispatchMountainProviderRequest(<Method>, <Args>) ->
//!   Result<Option<Value>>`: maps a Mountain `$provide*`/`$prepare*`/
//!   `$resolve*`/`$release*` reverse request to the provider registration
//!   built-in and forwards it through `InvokeProviderCallback`.
//! - `MUST` never override the limits of a runtime passed to `WithRuntime`.
//!
//! ## Limits
//!
//! - `HostStats::api_calls` is the API bridge's `total_calls` and
//!   `uptime_seconds` is whole seconds since the host was constructed;
//!   `total_activation_time_ms` is copied from the extension manager's stats.
//! - `ActivateAll` wraps a failed `ActivationResult`'s string error in a fresh
//!   `anyhow::Error`, so only the `Err` path preserves a typed
//!   `ActivationError`.
//! - `shutdown` runs every cleanup step (deactivate, close transport, WASM
//!   shutdown) and returns the first error after logging each.
//! - Host events are emitted only for the five `workspace.fs.*` mutating
//!   built-ins and only after the bridge answered `success: true`; their
//!   payload is `{ files: [<uri>] }` (or `{ files: [{ oldUri, newUri }] }` for
//!   rename), not the full workbench event object, and no `waitUntil` work is
//!   supported. Other host events still have no caller.

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::RwLock;

use crate::{
	Host::{
		APIBridge::{APIBridgeImpl, APICallRequest, APICallResponse},
		Activation,
		Activation::{
			ActivationReport::{self, Failure},
			Result::ActivationResult,
		},
		Config::HostConfig,
		ExtensionManager::ExtensionManagerImpl,
	},
	Transport::Strategy::Transport,
	WASM::{
		EventDispatcher::EventDispatchResult,
		Runtime::{WASMConfig, WASMRuntime},
	},
	dev_log,
};

/// Main extension host controller
pub struct ExtensionHostImpl {
	/// Host configuration
	config:HostConfig,

	/// Transport for communication
	transport:Arc<Transport>,

	/// Extension manager
	extension_manager:Arc<ExtensionManagerImpl>,

	/// Activation engine
	activation_engine:Arc<Activation::ActivationEngine::ActivationEngine>,

	/// WASM runtime
	wasm_runtime:Arc<WASMRuntime>,

	/// VS Code API bridge the host dispatches API calls through
	api_bridge:Arc<APIBridgeImpl>,

	/// When the host was constructed (for `HostStats::uptime_seconds`)
	started_at:std::time::Instant,

	/// Active extensions
	active_extensions:Arc<RwLock<Vec<String>>>,

	/// Host state
	state:Arc<RwLock<HostState>>,
}

/// Host state
#[derive(Debug, Clone, PartialEq)]
pub enum HostState {
	/// Host has been created but not initialized
	Created,

	/// Host is ready to accept extensions
	Ready,

	/// Host is running with active extensions
	Running,

	/// Host is shutting down
	ShuttingDown,

	/// Host has been terminated
	Terminated,
}

/// Host statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct HostStats {
	/// Number of loaded extensions
	pub loaded_extensions:usize,

	/// Number of active extensions
	pub active_extensions:usize,

	/// Total number of activations
	pub total_activations:u64,

	/// Total activation time in milliseconds
	pub total_activation_time_ms:u64,

	/// Number of API calls made
	pub api_calls:u64,

	/// Number of errors encountered
	pub errors:u64,

	/// Host uptime in seconds
	pub uptime_seconds:u64,
}

impl ExtensionHostImpl {
	/// Create a new extension host
	///
	/// # Arguments
	///
	/// * `transport` - The communication transport to use
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// use LibraryGrove::{
	/// 	Host::ExtensionHost::ExtensionHostImpl,
	/// 	Transport::Strategy::Transport,
	/// };
	///
	/// # async fn example() -> anyhow::Result<()> {
	/// let transport = Transport::default();
	/// let host = ExtensionHostImpl::new(transport).await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn new(transport:Transport) -> Result<Self> {
		Self::WithConfig(transport, HostConfig::default()).await
	}

	/// Create a new extension host with custom configuration
	///
	/// Convenience constructor: the WASM runtime is built from
	/// [`WASMConfig::default()`]. Callers carrying limits from the command line
	/// (memory limit, execution time, WASI) must use [`Self::WithRuntime`] or
	/// go through `RuntimeBuild`, which builds the runtime from those values.
	pub async fn WithConfig(
		transport:Transport,

		config:HostConfig,
	) -> Result<Self> {
		Self::WithRuntime(
			transport,
			Arc::new(WASMRuntime::new(WASMConfig::default()).await?),
			config,
		)
		.await
	}

	/// Create a new extension host around an already-built WASM runtime
	///
	/// The supplied runtime is the one the host uses, so its
	/// `memory_limit_mb`, `max_execution_time_ms` and `enable_wasi` are the
	/// live limits. This module never overrides them.
	pub async fn WithRuntime(
		transport:Transport,

		wasm_runtime:Arc<WASMRuntime>,

		config:HostConfig,
	) -> Result<Self> {
		dev_log!("grove", "Creating extension host with config: {:?}", config);

		dev_log!(
			"grove",
			"Using WASM runtime config: {:?}",
			wasm_runtime.config()
		);

		let transport = Arc::new(transport);

		// Connect transport
		transport.connect().await.context("Failed to connect transport")?;

		// Create extension manager
		let extension_manager = Arc::new(ExtensionManagerImpl::new(
			Arc::clone(&wasm_runtime),
			config.clone(),
		));

		// Create activation engine
		let activation_engine =
			Arc::new(Activation::ActivationEngine::ActivationEngine::new(
				Arc::clone(&extension_manager),
				config.clone(),
			));

		// Wire the activation engine's live-guest dispatcher into the API
		// bridge so event subscriptions and provider callbacks can reach WASM
		// extensions.
		let api_bridge =
			Arc::new(APIBridgeImpl::NewWithTransport(Arc::clone(&transport)));

		api_bridge
			.SetEventDispatcher(Some(Arc::clone(activation_engine.Events())));

		dev_log!("grove", "Extension host created successfully");

		Ok(Self {
			activation_engine,
			active_extensions:Arc::new(RwLock::new(Vec::new())),
			api_bridge,
			config,
			extension_manager,
			started_at:std::time::Instant::now(),
			state:Arc::new(RwLock::new(HostState::Created)),
			transport,
			wasm_runtime,
		})
	}

	/// Load an extension from a path
	pub async fn LoadExtension(&self, path:&PathBuf) -> Result<String> {
		dev_log!("extensions", "Loading extension from: {:?}", path);

		let extension_id = self
			.extension_manager
			.LoadExtension(path)
			.await
			.context("Failed to load extension")?;

		dev_log!("extensions", "Extension loaded: {}", extension_id);

		*self.state.write().await = HostState::Ready;

		Ok(extension_id)
	}

	/// Unload an extension
	pub async fn UnloadExtension(&self, extension_id:&str) -> Result<()> {
		dev_log!("extensions", "Unloading extension: {}", extension_id);

		self.extension_manager
			.UnloadExtension(extension_id)
			.await
			.context("Failed to unload extension")?;

		dev_log!("extensions", "Extension unloaded: {}", extension_id);

		Ok(())
	}

	/// Activate an extension
	///
	/// Returns the result the activation engine produced. A guest that traps
	/// while `activate` runs is an `Err` whose chain still carries the typed
	/// `ActivationError`, so the trap code is not lost on the way out.
	pub async fn activate(
		&self,

		extension_id:&str,
	) -> Result<ActivationResult> {
		dev_log!("extensions", "Activating extension: {}", extension_id);

		let start = std::time::Instant::now();

		let result = self
			.activation_engine
			.activate(extension_id)
			.await
			.context("Failed to activate extension")?;

		let elapsed = start.elapsed().as_millis() as u64;

		if result.success {
			dev_log!(
				"extensions",
				"Extension activated in {}ms: {}",
				elapsed,
				extension_id
			);

			// Track active extension
			let mut active = self.active_extensions.write().await;

			if !active.contains(&extension_id.to_string()) {
				active.push(extension_id.to_string());
			}

			*self.state.write().await = HostState::Running;
		} else {
			dev_log!(
				"extensions",
				"error: extension activation failed: {}",
				extension_id
			);
		}

		Ok(result)
	}

	/// Deactivate an extension
	pub async fn deactivate(&self, extension_id:&str) -> Result<()> {
		dev_log!("extensions", "Deactivating extension: {}", extension_id);

		self.activation_engine
			.deactivate(extension_id)
			.await
			.context("Failed to deactivate extension")?;

		// Remove from active extensions
		let mut active = self.active_extensions.write().await;

		active.retain(|id| id != extension_id);

		// Drop the extension's bridge state so a deactivated guest no longer
		// receives events, its provider callbacks are no longer routed and its
		// retained namespace handles are disposed.
		let Removed = self.api_bridge.RemoveExtension(extension_id);

		dev_log!(
			"extensions",
			"Removed {} API bridge records for deactivated extension {}",
			Removed,
			extension_id
		);

		dev_log!("extensions", "Extension deactivated: {}", extension_id);

		Ok(())
	}

	/// Activate all loaded extensions
	///
	/// Every extension is attempted and every outcome is reported: the
	/// returned report carries the ones that activated and the ones that did
	/// not, each failure with its typed reason. A caller that needs a non-zero
	/// exit on failure inspects `is_complete` instead of counting log lines.
	pub async fn ActivateAll(
		&self,
	) -> Result<ActivationReport::ActivationReport> {
		dev_log!("extensions", "Activating all extensions");

		let extensions = self.extension_manager.ListExtensions().await;

		let mut report = ActivationReport::ActivationReport::New();

		for extension_id in extensions {
			match self.activate(&extension_id).await {
				Ok(result) if result.success => report.activated.push(result),

				Ok(result) => {
					let reason = result.error.unwrap_or_else(|| {
						"activation reported failure".to_string()
					});

					dev_log!(
						"extensions",
						"error: failed to activate {}: {}",
						extension_id,
						reason
					);

					report.failed.push(ActivationReport::Failure::Struct {
						error:anyhow::anyhow!(reason),
						extension_id,
					});
				},

				Err(error) => {
					dev_log!(
						"extensions",
						"error: failed to activate {}: {:#}",
						extension_id,
						error
					);

					report.failed.push(ActivationReport::Failure::Struct {
						error,
						extension_id,
					});
				},
			}
		}

		dev_log!(
			"extensions",
			"warn: activated {} extensions, {} failed",
			report.activated.len(),
			report.failed.len()
		);

		Ok(report)
	}

	/// Deactivate all active extensions
	pub async fn DeactivateAll(&self) -> Result<()> {
		dev_log!("extensions", "Deactivating all extensions");

		let active = self.active_extensions.read().await.clone();

		for extension_id in active {
			match self.deactivate(&extension_id).await {
				Err(e) => {
					dev_log!(
						"extensions",
						"error: failed to deactivate {}: {}",
						extension_id,
						e
					);
				},

				Ok(_) => {},
			}
		}

		*self.state.write().await = HostState::Ready;

		Ok(())
	}

	/// Get host statistics
	pub async fn stats(&self) -> HostStats {
		let active_extensions = self.active_extensions.read().await.len();

		let loaded_extensions =
			self.extension_manager.ListExtensions().await.len();

		let extension_stats = self.extension_manager.stats().await;

		HostStats {
			active_extensions,

			api_calls:self.api_bridge.stats().await.total_calls,

			errors:extension_stats.errors,

			loaded_extensions,

			total_activation_time_ms:extension_stats.total_activation_time_ms,

			total_activations:extension_stats.total_activated as u64,

			uptime_seconds:self.started_at.elapsed().as_secs(),
		}
	}

	/// Dispatch one VS Code API call through the host's API bridge.
	pub async fn CallAPI(
		&self,

		request:APICallRequest,
	) -> Result<APICallResponse> {
		let Method = request.api_method.clone();

		let Arguments = request.arguments.clone();

		let Response = self.api_bridge.Call(request).await?;

		if Response.success {
			self.Emit_Host_Events(&Method, &Arguments).await;
		}

		Ok(Response)
	}

	/// Emit the workbench events that follow a successful file-system call.
	async fn Emit_Host_Events(
		&self,

		method:&str,

		arguments:&[serde_json::Value],
	) {
		let mut Events:Vec<(&str, serde_json::Value)> = Vec::new();

		match method {
			"workspace.fs.createDirectory" | "workspace.fs.writeFile" => {
				if let Some(Uri) = arguments.first() {
					Events.push((
						"workspace.onDidCreateFiles",
						json!({ "files": [Uri] }),
					));
				}
			},

			"workspace.fs.delete" => {
				if let Some(Uri) = arguments.first() {
					Events.push((
						"workspace.onDidDeleteFiles",
						json!({ "files": [Uri] }),
					));
				}
			},

			"workspace.fs.rename" => {
				if let (Some(Old), Some(New)) =
					(arguments.first(), arguments.get(1))
				{
					Events.push((
						"workspace.onDidRenameFiles",
						json!({ "files": [{ "newUri": New, "oldUri": Old }] }),
					));
				}
			},

			"workspace.fs.copy" => {
				if let Some(Target) = arguments.get(1) {
					Events.push((
						"workspace.onDidCreateFiles",
						json!({ "files": [Target] }),
					));
				}
			},

			_ => {},
		}

		for (Event, Payload) in Events {
			let _ = self.api_bridge.EmitEvent(Event, &Payload).await;
		}
	}

	/// Get the API bridge
	pub fn APIBridge(&self) -> &Arc<APIBridgeImpl> { &self.api_bridge }

	/// Deliver one host event to every active WASM guest.
	pub async fn DispatchEvent(
		&self,

		event:&str,

		payload:&serde_json::Value,
	) -> Vec<EventDispatchResult> {
		self.activation_engine.DispatchEventToActive(event, payload).await
	}

	/// Deliver one host event to the extensions subscribed through the API
	/// bridge.
	pub async fn EmitEvent(
		&self,

		event:&str,

		payload:&serde_json::Value,
	) -> Vec<EventDispatchResult> {
		self.api_bridge.EmitEvent(event, payload).await
	}

	/// Route one provider callback to the extension that registered it.
	pub async fn InvokeProviderCallback(
		&self,

		provider:&str,

		id:&str,

		callback:&str,

		args:serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		self.api_bridge
			.InvokeProviderCallback(provider, id, callback, args)
			.await
	}

	/// Dispatch one Mountain provider reverse request to the guest that
	/// registered the matching provider.
	///
	/// The method name is mapped through `Provider_Registration_Of` and the
	/// provider handle is read from the first argument; an unmapped method or
	/// missing handle returns `Ok(None)`.
	pub async fn DispatchMountainProviderRequest(
		&self,

		method:&str,

		args:&serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		self.api_bridge
			.DispatchMountainProviderRequest(method, args)
			.await
	}

	/// Get host state
	pub async fn state(&self) -> HostState { self.state.read().await.clone() }

	/// Get the transport
	pub fn transport(&self) -> &Transport { self.transport.as_ref() }

	/// Get the extension manager
	pub fn ExtensionManager(&self) -> &Arc<ExtensionManagerImpl> {
		&self.extension_manager
	}

	/// Get the activation engine
	pub fn ActivationEngine(
		&self,
	) -> &Arc<Activation::ActivationEngine::ActivationEngine> {
		&self.activation_engine
	}

	/// Get the WASM runtime
	pub fn WASMRuntime(&self) -> &Arc<WASMRuntime> { &self.wasm_runtime }

	/// Shutdown the host and clean up resources
	pub async fn shutdown(&self) -> Result<()> {
		dev_log!("lifecycle", "Shutting down extension host");

		*self.state.write().await = HostState::ShuttingDown;

		let mut FirstError:Option<anyhow::Error> = None;

		// Deactivate all extensions
		if let Err(e) = self.DeactivateAll().await {
			dev_log!(
				"lifecycle",
				"error: error deactivating extensions during shutdown: {}",
				e
			);

			if FirstError.is_none() {
				FirstError = Some(e);
			}
		}

		// Close transport
		if let Err(e) = self.transport.close().await {
			dev_log!(
				"lifecycle",
				"error: error closing transport during shutdown: {}",
				e
			);

			if FirstError.is_none() {
				FirstError = Some(e);
			}
		}

		// Shutdown WASM runtime
		if let Err(e) = self.wasm_runtime.shutdown().await {
			dev_log!("wasm", "error: error shutting down WASM runtime: {}", e);

			if FirstError.is_none() {
				FirstError = Some(e);
			}
		}

		*self.state.write().await = HostState::Terminated;

		dev_log!("lifecycle", "Extension host shutdown complete");

		match FirstError {
			Some(e) => Err(e),

			None => Ok(()),
		}
	}
}

impl Drop for ExtensionHostImpl {
	fn drop(&mut self) {
		dev_log!("lifecycle", "ExtensionHost dropped");
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	#[tokio::test]
	async fn test_host_state() {
		assert_eq!(HostState::Created, HostState::Created);

		assert_eq!(HostState::Ready, HostState::Ready);

		assert_eq!(HostState::Running, HostState::Running);
	}

	#[test]
	fn test_host_stats_default() {
		let stats = HostStats::default();

		assert_eq!(stats.loaded_extensions, 0);

		assert_eq!(stats.active_extensions, 0);
	}

	#[test]
	fn test_host_config_default() {
		let config = HostConfig::default();

		assert_eq!(config.max_extensions, 100);

		assert_eq!(config.lazy_activation, true);
	}
}
