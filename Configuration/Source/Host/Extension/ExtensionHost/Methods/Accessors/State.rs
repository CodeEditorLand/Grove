//! # Host::Extension::ExtensionHost::Methods::Accessors::State: Get host state
//!
//! ## Contract
//!
//! - Get host state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {
	/// Get host state
	pub async fn state(&self) -> HostState { self.state.read().await.clone() }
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
