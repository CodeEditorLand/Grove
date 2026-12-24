//! # Host::Extension::ExtensionHost::Methods::Construction::WithConfig: Create a new extension host with custom configuration
//!
//! ## Contract
//!
//! - Create a new extension host with custom configuration.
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
	/// Create a new extension host with custom configuration
	///
	/// Convenience constructor: the WASM runtime is built from
	/// [`WASMConfig::default()`]. Callers carrying limits from the command line
	/// (memory limit, execution time, WASI) must use [`Self::WithRuntime`] or
	/// go through `RuntimeBuild`, which builds the runtime from those values.
	pub async fn WithConfig(
		transport:Transport,

		config:HostConfig,
	) -> Result<Self> {
		Self::WithRuntime(
			transport,
			Arc::new(WASMRuntime::new(WASMConfig::default()).await?),
			config,
		)
		.await
	}
}
