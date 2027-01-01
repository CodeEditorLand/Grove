//! # Host::Extension::ExtensionHost::Methods::Accessors::Stats: Get host statistics
//!
//! ## Contract
//!
//! - Get host statistics.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {
	/// Get host statistics
	pub async fn stats(&self) -> HostStatsRow {
		let active_extensions = self.active_extensions.read().await.len();

		let loaded_extensions =
			self.extension_manager.ListExtensions().await.len();

		let extension_stats = self.extension_manager.stats().await;

		HostStatsRow::From_Body(
			String::from("Grove.HostStats"),
			HostStats {
				active_extensions,

				api_calls: self.api_bridge.stats().await.total_calls,

				errors: extension_stats.Body.errors,

				loaded_extensions,

				total_activation_time_ms: extension_stats
					.Body
					.total_activation_time_ms,

				total_activations: extension_stats.Body.total_activated as u64,

				uptime_seconds: self.started_at.Uptime().as_secs(),
			},
		)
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
			ExtensionHost::{
				Contract::HostStats::{
					ContractHostStats as HostStats,
					HostStatsRow,
				},
				ExtensionExtensionHost,
			},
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
