//! # Host::Extension::ExtensionHost::Methods::Accessors::Stats: Get host statistics
//!
//! ## Contract
//!
//! - Get host statistics.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Host::Extension::ExtensionHost::Struct;

use crate::Host::Extension::ExtensionHost::Contract::HostStats::Struct as HostStats;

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
	/// Get host statistics
	pub async fn stats(&self) -> HostStats {
		let active_extensions = self.active_extensions.read().await.len();

		let loaded_extensions =
			self.extension_manager.ListExtensions().await.len();

		let extension_stats = self.extension_manager.stats().await;

		HostStats {
			active_extensions,

			api_calls:self.api_bridge.stats().await.total_calls,

			errors:extension_stats.errors,

			loaded_extensions,

			total_activation_time_ms:extension_stats.total_activation_time_ms,

			total_activations:extension_stats.total_activated as u64,

			uptime_seconds:self.started_at.elapsed().as_secs(),
		}
	}
}
