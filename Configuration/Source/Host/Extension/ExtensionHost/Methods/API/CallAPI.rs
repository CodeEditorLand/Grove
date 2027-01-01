//! # Host::Extension::ExtensionHost::Methods::API::CallAPI: Dispatch one VS Code API call through the host's API bridge
//!
//! ## Contract
//!
//! - Dispatch one VS Code API call through the host's API bridge.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {

	/// Dispatch one VS Code API call through the host's API bridge.
	pub async fn CallAPI(
		&self,

		request:APICallRequest,
	) -> Result<APICallResponse> {
		// Only the five mutating `workspace.fs.*` built-ins emit host events.
		// For every other API call, do not deep-clone the argument list just
		// to hand it to an emitter that ignores it.
		let Emits = matches!(
			request.api_method.as_str(),

			"workspace.fs.createDirectory"
				| "workspace.fs.writeFile"
				| "workspace.fs.delete"
				| "workspace.fs.rename"
				| "workspace.fs.copy"
		);

		if !Emits {
			return self.api_bridge.Call(request).await;
		}

		let Method = request.api_method.clone();

		let Arguments = request.arguments.clone();

		let Response = self.api_bridge.Call(request).await?;

		if Response.success {
			self.Emit_Host_Events(&Method, &Arguments).await;
		}

		Ok(Response)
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
