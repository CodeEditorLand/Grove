//! # Host::Extension::ExtensionHost::Methods::Construction::New: Create a new extension host
//!
//! ## Contract
//!
//! - Create a new extension host.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {

	/// Create a new extension host
	///
	/// # Arguments
	///
	/// * `transport` - The communication transport to use
	///
	/// # Examples
	///
	/// ```rust,no_run
	/// use LibraryGrove::{
	/// 	Host::Extension::ExtensionHost::ExtensionHostImpl,
	/// 	Transport::Strategy::Transport,
	/// };
	///
	/// # async fn example() -> anyhow::Result<()> {
	/// let transport = Transport::default();
	/// let host = ExtensionHostImpl::new(transport).await?;
	/// # Ok(())
	/// # }
	/// ```
	pub async fn new(transport:Transport) -> Result<Self> {
		Self::WithConfig(transport, HostConfig::default()).await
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
