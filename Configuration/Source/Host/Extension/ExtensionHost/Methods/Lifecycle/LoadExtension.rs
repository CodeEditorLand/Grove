//! # Host::Extension::ExtensionHost::Methods::Lifecycle::LoadExtension: Load an extension from a path
//!
//! ## Contract
//!
//! - Load an extension from a path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {
	/// Load an extension from a path
	pub async fn LoadExtension(&self, path: &PathBuf) -> Result<String> {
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
