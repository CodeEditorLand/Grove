//! # Host::Extension::ExtensionManager::Methods::Lifecycle::UpdateState: update the state of a loaded extension: refuses an unknown id and increments the activation or deactivation counter for the new state
//!
//! ## Contract
//!
//! - update the state of a loaded extension: refuses an unknown id and
//!   increments the activation or deactivation counter for the new state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ExtensionExtensionManager {
	/// Update the state of a loaded extension: refuses an unknown id and
	/// increments the activation or deactivation counter for the new state.
	pub async fn UpdateState(
		&self,

		extension_id: &str,

		state: ExtensionState,
	) -> Result<()> {
		let mut Activated = false;

		let mut Deactivated = false;

		if self
			.extensions
			.update(extension_id, |_, info| {
				info.Body.state = state;

				if state == ExtensionState::Activated {
					info.Body.activated_at =
						Some(Hosted::Time::Now_Seconds::Fn());

					Activated = true;
				} else if state == ExtensionState::Deactivated {
					Deactivated = true;
				}
			})
			.is_none()
		{
			return Err(anyhow::anyhow!(
				"Extension not found: {}",
				extension_id
			));
		}

		if Activated {
			let mut stats = self.stats.write().await;

			stats.Body.total_activated += 1;
		} else if Deactivated {
			let mut stats = self.stats.write().await;

			stats.Body.total_deactivated += 1;
		}

		Ok(())
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Host::{
		Configuration::Config::ConfigurationConfiguration as HostConfig,
		Extension::ExtensionManager::{
			Contract::ExtensionState::ContractExtensionState as ExtensionState,
			ExtensionExtensionManager,
		},
	},
	WASM::Engine::Runtime::EngineRuntime as WASMRuntime,
	dev_log,
};
