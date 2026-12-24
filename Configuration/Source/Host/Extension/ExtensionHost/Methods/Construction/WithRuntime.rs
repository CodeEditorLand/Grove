//! # Host::Extension::ExtensionHost::Methods::Construction::WithRuntime: Create a new extension host around an already-built WASM runtime
//!
//! ## Contract
//!
//! - Create a new extension host around an already-built WASM runtime.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Host::Extension::ExtensionHost::Struct;

use crate::Host::Extension::ExtensionHost::Contract::HostState::Enum as HostState;

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::json;
use tokio::sync::RwLock;

use crate::{
	Host::{
		Configuration::Config::Struct as HostConfig,
		Extension::ExtensionManager::Struct as ExtensionManagerImpl,
		Runtime::{
			APIBridge::{
				APIBridgeImpl::Struct as APIBridgeImpl,
				Contract::{
					APICallRequest::Struct as APICallRequest,
					APICallResponse::Struct as APICallResponse,
				},
			},
			Activation,
			Activation::{
				Contract::Result::ActivationResult,
				Event::ActivationReport::{self, Failure},
			},
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	WASM::{
		Bridge::EventDispatcher::EventDispatchResult::Struct as EventDispatchResult,
		Engine::Runtime::{
			Contract::WASMConfig::Struct as WASMConfig,
			Struct as WASMRuntime,
		},
	},
	dev_log,
};

impl Struct {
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
			Arc::new(Activation::Engine::ActivationEngine::Struct::new(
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
}
