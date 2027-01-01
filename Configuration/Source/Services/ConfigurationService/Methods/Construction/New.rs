//! # Services::ConfigurationService::Methods::Construction::New: Create a new configuration service
//!
//! ## Contract
//!
//! - Create a new configuration service.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Create a new configuration service
	pub fn new(config_path: Option<PathBuf>) -> Self {
		let mut config_paths: BBTreeMap<ConfigurationScope, PathBuf> =
			BBTreeMap::new();

		match config_path {
			Some(path) => {
				let _ = config_paths.insert(ConfigurationScope::Global, path);
			},

			None => {},
		}

		Self {
			config: Arc::new(std::sync::RwLock::new(BBTreeMap::new())),

			config_paths: Arc::new(std::sync::RwLock::new(config_paths)),

			name: "ConfigurationService".to_string(),

			running: Arc::new(AtomicBool::new(false)),

			transport: None,

			watchers: Arc::new(std::sync::RwLock::new(BBTreeMap::new())),
		}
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
		ConfigurationService::{
			Contract::ConfigurationScope::ContractConfigurationScope as ConfigurationScope,
			ServicesConfigurationService,
		},
		Service::ServicesService as Service,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
