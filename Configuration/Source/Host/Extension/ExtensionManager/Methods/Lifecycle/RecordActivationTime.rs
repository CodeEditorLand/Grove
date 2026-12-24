//! # Host::Extension::ExtensionManager::Methods::Lifecycle::RecordActivationTime: Add one activation's measured time to `stats.total_activation_time_ms`
//!
//! ## Contract
//!
//! - Add one activation's measured time to `stats.total_activation_time_ms`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Host::Extension::ExtensionManager::Struct;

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
	/// Add one activation's measured time to `stats.total_activation_time_ms`.
	pub async fn RecordActivationTime(&self, millis:u64) {
		let mut Stats = self.stats.write().await;

		Stats.total_activation_time_ms =
			Stats.total_activation_time_ms.saturating_add(millis);
	}
}
