//! # Host::Extension::ExtensionHost::Methods::Events::DispatchMountainProviderRequest: dispatch one Mountain provider reverse request to the guest that registered the matching provider
//!
//! ## Contract
//!
//! - dispatch one Mountain provider reverse request to the guest that
//!   registered the matching provider.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {
	/// Dispatch one Mountain provider reverse request to the guest that
	/// registered the matching provider.
	///
	/// The method name is mapped through `Provider_Registration_Of` and the
	/// provider handle is read from the first argument; an unmapped method or
	/// missing handle returns `Ok(None)`.
	pub async fn DispatchMountainProviderRequest(
		&self,

		method: &str,

		args: &serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		self.api_bridge.DispatchMountainProviderRequest(method, args).await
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
