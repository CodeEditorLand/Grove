//! # Host::Extension::ExtensionHost::Methods::Accessors::State: Get host state
//!
//! ## Contract
//!
//! - Get host state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Get host state
	pub async fn state(&self) -> HostState { self.state.read().await.clone() }
}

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
