//! # Host::Extension::ExtensionHost: the extension host controller
//!
//! ## Contract
//!
//! - `Methods::Construction::{New(<Transport>) -> Result<Self>,
//!   WithConfig(<Transport>, <Config>) -> Result<Self>}`: build a host around
//!   `WASMConfig::default()`; `WithRuntime` accepts an already-built runtime
//!   whose limits are used unchanged.
//! - `WithRuntime` connects the transport before constructing the manager and
//!   engine; a connection failure returns `Err` with context.
//! - `Methods::Lifecycle::LoadExtension(<Path>) -> Result<String>`: delegates
//!   to `ExtensionManager` and sets state to `Ready`.
//! - `Methods::Lifecycle::Activate::activate(<ExtensionID>) ->
//!   Result<ActivationResult>`: returns the engine's result; on success adds
//!   the id to `active_extensions` and sets state to `Running`; an engine error
//!   returns `Err` with context.
//! - `Methods::Lifecycle::Deactivate::deactivate(<ExtensionID>) -> Result<()>`:
//!   deactivates through the activation engine, removes the id from
//!   `active_extensions`, and purges the API bridge's event subscriptions,
//!   provider registrations, command registrations and retained handles for
//!   that extension (disposing the handles).
//! - `Methods::Lifecycle::ActivateAll() -> Result<ActivationReport>`: attempts
//!   every loaded extension, recording successes in `activated` and failures in
//!   `failed`.
//! - `Methods::Lifecycle::Shutdown::shutdown() -> Result<()>`: moves through
//!   `ShuttingDown` to `Terminated`, logging but not propagating deactivation,
//!   transport-close and runtime-shutdown errors.
//! - `Methods::API::CallAPI(<APICallRequest>) -> Result<APICallResponse>`:
//!   dispatches one VS Code API call through the host's `APIBridgeImpl`;
//!   `APIBridge()` exposes the bridge. The bridge shares the host transport, so
//!   built-ins such as `workspace.fs.*` and `env.clipboard.*` round-trip to
//!   Mountain. After a successful
//!   `workspace.fs.createDirectory`/`writeFile`/`delete`/`rename`/`copy`, the
//!   host emits the matching `workspace.onDidCreateFiles` / `onDidDeleteFiles`
//!   / `onDidRenameFiles` event to subscribed extensions.
//! - `Methods::Events::DispatchEvent(<Event>, <Payload>) ->
//!   Vec<EventDispatchResult>`: delivers a host event to every active WASM
//!   guest's `on_event` export through the activation engine's live-guest
//!   dispatcher.
//! - `Methods::Events::EmitEvent(<Event>, <Payload>) ->
//!   Vec<EventDispatchResult>`: delivers an event to the extensions that
//!   subscribed through the API bridge.
//! - `Methods::Events::InvokeProviderCallback(<Provider>, <ID>, <Callback>,
//!   <Args>) -> Result<Option<Value>>`: routes a provider callback to the
//!   registering extension's guest through the API bridge's registration table.
//! - `Methods::Events::DispatchMountainProviderRequest(<Method>, <Args>) ->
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
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `HostState`, `HostStats`.
//! - `Drop`: the `Drop` impl.
//! - `Methods`: `Accessors`, `API`, `Construction`, `Events`, `Lifecycle`.
//! - `Test`: the host tests.

pub mod Contract;

pub mod Drop;

pub mod Methods;

#[cfg(test)]
mod Test;

/// Main extension host controller
pub struct ExtensionExtensionHost {
	/// Host configuration
	pub(in crate::Host::Extension::ExtensionHost) config: HostConfig,

	/// Transport for communication
	pub(in crate::Host::Extension::ExtensionHost) transport: Arc<Transport>,

	/// Extension manager
	pub(in crate::Host::Extension::ExtensionHost) extension_manager:
		Arc<ExtensionManagerImpl>,

	/// Activation engine
	pub(in crate::Host::Extension::ExtensionHost) activation_engine:
		Arc<Activation::Engine::ActivationEngine::EngineActivationEngine>,

	/// WASM runtime
	pub(in crate::Host::Extension::ExtensionHost) wasm_runtime:
		Arc<WASMRuntime>,

	/// VS Code API bridge the host dispatches API calls through
	pub(in crate::Host::Extension::ExtensionHost) api_bridge:
		Arc<APIBridgeImpl>,

	/// When the host was constructed (for `HostStats::uptime_seconds`)
	pub(in crate::Host::Extension::ExtensionHost) started_at:
		Hosted::Time::System_Clock::System_Clock,

	/// Active extensions
	pub(in crate::Host::Extension::ExtensionHost) active_extensions:
		Arc<RwLock<Vec<String>>>,

	/// Host state
	pub(in crate::Host::Extension::ExtensionHost) state: Arc<RwLock<HostState>>,
}

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::RwLock;

use crate::{
	Host::{
		Configuration::Config::ConfigurationConfiguration as HostConfig,
		Extension::{
			ExtensionHost::Contract::{
				HostState::ContractHostState as HostState,
				HostStats::ContractHostStats as HostStats,
			},
			ExtensionManager::ExtensionExtensionManager as ExtensionManagerImpl,
		},
		Runtime::{
			APIBridge::{
				APIBridgeImpl::APIBridgeAPIBridgeImpl as APIBridgeImpl,
				Contract::{
					APICallRequest::ContractAPICallRequest as APICallRequest,
					APICallResponse::ContractAPICallResponse as APICallResponse,
				},
			},
			Activation,
			Activation::{
				Contract::Result::ActivationResult,
				Event::ActivationReport::{self, Failure},
			},
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::{
		Bridge::EventDispatcher::EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		Engine::Runtime::{
			Contract::WASMConfig::WASMConfiguration as WASMConfig,
			EngineRuntime as WASMRuntime,
		},
	},
	dev_log,
};
