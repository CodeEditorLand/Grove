//! # Host::Extension::ExtensionHost::Methods::Lifecycle::Deactivate: Deactivate an extension
//!
//! ## Contract
//!
//! - Deactivate an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {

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
			ExtensionHost::ExtensionExtensionHost,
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
