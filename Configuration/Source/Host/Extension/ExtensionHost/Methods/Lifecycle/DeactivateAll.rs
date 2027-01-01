//! # Host::Extension::ExtensionHost::Methods::Lifecycle::DeactivateAll: Deactivate all active extensions
//!
//! ## Contract
//!
//! - Deactivate all active extensions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {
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
