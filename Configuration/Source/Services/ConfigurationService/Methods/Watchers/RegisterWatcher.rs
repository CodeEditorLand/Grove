//! # Services::ConfigurationService::Methods::Watchers::RegisterWatcher: Register a configuration watcher
//!
//! ## Contract
//!
//! - Register a configuration watcher.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Register a configuration watcher
	pub async fn RegisterWatcher<F>(&self, key: String, callback: F)
	where
		F: Fn(String, Value) -> Result<()> + Send + Sync + 'static, {
		let key_clone = key.clone();

		if let Ok(mut Watchers) = self.watchers.write() {
			Watchers
				.entry(key)
				.or_default()
				.push(Arc::new(RwLock::new(callback)));
		}

		dev_log!(
			"config",
			"Registered configuration watcher for: {}",
			key_clone
		);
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
