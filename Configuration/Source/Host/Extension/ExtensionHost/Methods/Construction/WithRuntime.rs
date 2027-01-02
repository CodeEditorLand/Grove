//! # Host::Extension::ExtensionHost::Methods::Construction::WithRuntime: Create a new extension host around an already-built WASM runtime
//!
//! ## Contract
//!
//! - Create a new extension host around an already-built WASM runtime.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {
	/// Create a new extension host around an already-built WASM runtime
	///
	/// The supplied runtime is the one the host uses, so its
	/// `memory_limit_mb`, `max_execution_time_ms` and `enable_wasi` are the
	/// live limits. This module never overrides them.
	pub async fn WithRuntime(
		transport: Transport,

		wasm_runtime: Arc<WASMRuntime>,

		config: HostConfig,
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
		let activation_engine = Arc::new(
			Activation::Engine::ActivationEngine::EngineActivationEngine::new(
				Arc::clone(&extension_manager),
				config.clone(),
			),
		);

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
			active_extensions: Arc::new(RwLock::new(Vec::new())),
			api_bridge,
			config,
			extension_manager,
			started_at: Hosted::Time::System_Clock::System_Clock::New(),
			state: Arc::new(RwLock::new(HostState::Created)),
			transport,
			wasm_runtime,
		})
	}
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
			ExtensionHost::{
				Contract::HostState::ContractHostState as HostState,
				ExtensionExtensionHost,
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
