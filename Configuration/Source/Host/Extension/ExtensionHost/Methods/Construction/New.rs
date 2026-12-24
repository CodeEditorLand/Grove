//! # Host::Extension::ExtensionHost::Methods::Construction::New: Create a new extension host
//!
//! ## Contract
//!
//! - Create a new extension host.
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
