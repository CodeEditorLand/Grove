//! # Host::Extension::ExtensionHost::Methods::Lifecycle::Activate: Activate an extension
//!
//! ## Contract
//!
//! - Activate an extension.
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
	/// Activate an extension
	///
	/// Returns the result the activation engine produced. A guest that traps
	/// while `activate` runs is an `Err` whose chain still carries the typed
	/// `ActivationError`, so the trap code is not lost on the way out.
	pub async fn activate(
		&self,

		extension_id:&str,
	) -> Result<ActivationResult> {
		dev_log!("extensions", "Activating extension: {}", extension_id);

		let start = std::time::Instant::now();

		let result = self
			.activation_engine
			.activate(extension_id)
			.await
			.context("Failed to activate extension")?;

		let elapsed = start.elapsed().as_millis() as u64;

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
