//! # Services::ConfigurationService::Methods::Accessors::GetWithDefault: Get a configuration value with a default
//!
//! ## Contract
//!
//! - Get a configuration value with a default.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Get a configuration value with a default
	pub async fn GetWithDefault(&self, key: &str, default: Value) -> Value {
		self.get(key).await.unwrap_or(default)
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
