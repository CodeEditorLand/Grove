//! # Services::ConfigurationService::Methods::Accessors::Get: Get a configuration value
//!
//! ## Contract
//!
//! - Get a configuration value.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Get a configuration value
	pub async fn get(&self, key: &str) -> Option<Value> {
		dev_log!("config", "Getting configuration value: {}", key);

		self.config
			.read()
			.ok()
			.and_then(|Config| Config.get(key).map(|v| v.Body.value.clone()))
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
