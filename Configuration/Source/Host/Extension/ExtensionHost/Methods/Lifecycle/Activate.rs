//! # Host::Extension::ExtensionHost::Methods::Lifecycle::Activate: Activate an extension
//!
//! ## Contract
//!
//! - Activate an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {
	/// Activate an extension
	///
	/// Returns the result the activation engine produced. A guest that traps
	/// while `activate` runs is an `Err` whose chain still carries the typed
	/// `ActivationError`, so the trap code is not lost on the way out.
	pub async fn activate(
		&self,

		extension_id: &str,
	) -> Result<ActivationResult> {
		dev_log!("extensions", "Activating extension: {}", extension_id);

		let Clock = Hosted::Time::System_Clock::System_Clock::New();

		let result = self
			.activation_engine
			.activate(extension_id)
			.await
			.context("Failed to activate extension")?;

		let elapsed = Clock.Uptime().as_millis() as u64;

		if result.success {
			dev_log!(
				"extensions",
				"Extension activated in {}ms: {}",
				elapsed,
				extension_id
			);

			// Track active extension
			let mut active = self.active_extensions.write().await;

			if !active.contains(&extension_id.to_string()) {
				active.push(extension_id.to_string());
			}

			*self.state.write().await = HostState::Running;
		} else {
			dev_log!(
				"extensions",
				"error: extension activation failed: {}",
				extension_id
			);
		}

		Ok(result)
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
