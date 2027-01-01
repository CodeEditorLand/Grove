//! # Services::ConfigurationService::Methods::Accessors::GetConfigPaths: Get configuration paths
//!
//! ## Contract
//!
//! - Get configuration paths.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Get configuration paths
	pub async fn GetConfigPaths(
		&self,
	) -> BBTreeMap<ConfigurationScope, PathBuf> {
		self.config_paths
			.read()
			.map(|Paths| Paths.iter().map(|(k, v)| (*k, v.clone())).collect())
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
		ConfigurationService::{
			Contract::ConfigurationScope::ContractConfigurationScope as ConfigurationScope,
			ServicesConfigurationService,
		},
		Service::ServicesService as Service,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
