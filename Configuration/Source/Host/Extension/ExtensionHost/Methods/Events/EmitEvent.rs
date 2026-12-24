//! # Host::Extension::ExtensionHost::Methods::Events::EmitEvent: Deliver one host event to the extensions subscribed through the API
//!
//! ## Contract
//!
//! - Deliver one host event to the extensions subscribed through the API.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Deliver one host event to the extensions subscribed through the API
	/// bridge.
	pub async fn EmitEvent(
		&self,

		event:&str,

		payload:&serde_json::Value,
	) -> Vec<EventDispatchResult> {
		self.api_bridge.EmitEvent(event, payload).await
	}
}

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
