//! # Host::Extension::ExtensionHost::Methods::Lifecycle::Shutdown: Shutdown the host and clean up resources
//!
//! ## Contract
//!
//! - Shutdown the host and clean up resources.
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
