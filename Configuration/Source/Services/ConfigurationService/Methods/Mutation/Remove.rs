//! # Services::ConfigurationService::Methods::Mutation::Remove: Remove a configuration value
//!
//! ## Contract
//!
//! - Remove a configuration value.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Remove a configuration value
	pub async fn remove(&self, key: String) -> Result<bool> {
		dev_log!("config", "Removing configuration value: {}", key);

		let removed = self
			.config
			.write()
			.map(|mut Config| Config.remove(&key).is_some())
			.unwrap_or(false);

		if removed {
			self.NotifyWatchers(key, Value::Null).await;
		}

		Ok(removed)
	}
}

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use anyhow::{Context, Result};
use serde_json::Value;
use tokio::sync::RwLock;

use crate::{
	Services::{
		ConfigurationService::ServicesConfigurationService,
		Service::ServicesService as Service,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
