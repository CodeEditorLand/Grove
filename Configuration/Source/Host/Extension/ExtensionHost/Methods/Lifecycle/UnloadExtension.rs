//! # Host::Extension::ExtensionHost::Methods::Lifecycle::UnloadExtension: Unload an extension
//!
//! ## Contract
//!
//! - Unload an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Host::Extension::ExtensionHost::Struct;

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
}
