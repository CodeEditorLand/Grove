//! # Host::Extension::ExtensionHost::Methods::Events::DispatchMountainProviderRequest: Dispatch one Mountain provider reverse request to the guest that
//!
//! ## Contract
//!
//! - Dispatch one Mountain provider reverse request to the guest that.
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
	/// Dispatch one Mountain provider reverse request to the guest that
	/// registered the matching provider.
	///
	/// The method name is mapped through `Provider_Registration_Of` and the
	/// provider handle is read from the first argument; an unmapped method or
	/// missing handle returns `Ok(None)`.
	pub async fn DispatchMountainProviderRequest(
		&self,

		method:&str,

		args:&serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		self.api_bridge.DispatchMountainProviderRequest(method, args).await
	}
}
