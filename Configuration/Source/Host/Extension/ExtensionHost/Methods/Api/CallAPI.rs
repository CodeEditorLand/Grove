//! # Host::Extension::ExtensionHost::Methods::Api::CallAPI: Dispatch one VS Code API call through the host's API bridge
//!
//! ## Contract
//!
//! - Dispatch one VS Code API call through the host's API bridge.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Dispatch one VS Code API call through the host's API bridge.
	pub async fn CallAPI(
		&self,

		request:APICallRequest,
	) -> Result<APICallResponse> {
		let Method = request.api_method.clone();

		let Arguments = request.arguments.clone();

		let Response = self.api_bridge.Call(request).await?;

		if Response.success {
			self.Emit_Host_Events(&Method, &Arguments).await;
		}

		Ok(Response)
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
