//! # Services::ConfigurationService::Methods::Accessors::GetAll: Get all configuration values
//!
//! ## Contract
//!
//! - Get all configuration values.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Get all configuration values
	pub async fn GetAll(&self) -> BBTreeMap<String, Value> {
		self.config
			.read()
			.map(|Config| {
				Config
					.iter()
					.map(|(k, v)| (k.clone(), v.Body.value.clone()))
					.collect()
			})
			.unwrap_or_default()
	}
}

use std::{
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use bbtree::unsync::BBTreeMap;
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
