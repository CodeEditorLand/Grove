//! # Host::Extension::ExtensionHost::Methods::Lifecycle::ActivateAll: Activate all loaded extensions
//!
//! ## Contract
//!
//! - Activate all loaded extensions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionHost {
	/// Activate all loaded extensions
	///
	/// Every extension is attempted and every outcome is reported: the
	/// returned report carries the ones that activated and the ones that did
	/// not, each failure with its typed reason. A caller that needs a non-zero
	/// exit on failure inspects `is_complete` instead of counting log lines.
	pub async fn ActivateAll(
		&self,
	) -> Result<ActivationReport::EventActivationReport> {
		dev_log!("extensions", "Activating all extensions");

		let extensions = self.extension_manager.ListExtensions().await;

		let mut report = ActivationReport::New::Fn();

		for extension_id in extensions {
			match self.activate(&extension_id).await {
				Ok(result) if result.success => report.activated.push(result),

				Ok(result) => {
					let reason = result.error.unwrap_or_else(|| {
						"activation reported failure".to_string()
					});

					dev_log!(
						"extensions",
						"error: failed to activate {}: {}",
						extension_id,
						reason
					);

					report.failed.push(
						ActivationReport::Failure::ActivationReportFailure {
							error: anyhow::anyhow!(reason),
							extension_id,
						},
					);
				},

				Err(error) => {
					dev_log!(
						"extensions",
						"error: failed to activate {}: {:#}",
						extension_id,
						error
					);

					report.failed.push(
						ActivationReport::Failure::ActivationReportFailure {
							error,
							extension_id,
						},
					);
				},
			}
		}

		dev_log!(
			"extensions",
			"warn: activated {} extensions, {} failed",
			report.activated.len(),
			report.failed.len()
		);

		Ok(report)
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
