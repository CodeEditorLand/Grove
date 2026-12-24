//! # Host::Extension::ExtensionManager::Methods::Lifecycle::UpdateState: Update the state of a loaded extension: refuses an unknown id and
//!
//! ## Contract
//!
//! - Update the state of a loaded extension: refuses an unknown id and.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Host::Extension::ExtensionManager::Struct;

use crate::Host::Extension::ExtensionManager::Contract::ExtensionState::Enum as ExtensionState;

use std::{
	path::{Path, PathBuf},
	sync::Arc,
};

use bbtree::BBTreeMap;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	Host::Configuration::Config::Struct as HostConfig,
	WASM::Engine::Runtime::Struct as WASMRuntime,
	dev_log,
};

impl Struct {
	/// Update the state of a loaded extension: refuses an unknown id and
	/// increments the activation or deactivation counter for the new state.
	pub async fn UpdateState(
		&self,

		extension_id:&str,

		state:ExtensionState,
	) -> Result<()> {
		let mut Activated = false;

		let mut Deactivated = false;

		if self
			.extensions
			.update(extension_id, |_, info| {
				info.state = state;

				if state == ExtensionState::Activated {
					info.activated_at =
						Some(G!(Since(std::time::SystemTime::now())));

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

			stats.total_activated += 1;
		} else if Deactivated {
			let mut stats = self.stats.write().await;

			stats.total_deactivated += 1;
		}

		Ok(())
	}
}
