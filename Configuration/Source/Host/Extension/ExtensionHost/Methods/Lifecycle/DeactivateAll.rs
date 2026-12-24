//! # Host::Extension::ExtensionHost::Methods::Lifecycle::DeactivateAll: Deactivate all active extensions
//!
//! ## Contract
//!
//! - Deactivate all active extensions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
