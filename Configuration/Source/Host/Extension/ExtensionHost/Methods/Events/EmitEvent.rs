//! # Host::Extension::ExtensionHost::Methods::Events::EmitEvent: deliver one host event to the extensions subscribed through the API bridge
//!
//! ## Contract
//!
//! - deliver one host event to the extensions subscribed through the API
//!   bridge.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {
	/// Deliver one host event to the extensions subscribed through the API
	/// bridge.
	pub async fn EmitEvent(
		&self,

		event: &str,

		payload: &serde_json::Value,
	) -> Vec<EventDispatchResult> {
		self.api_bridge.EmitEvent(event, payload).await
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
