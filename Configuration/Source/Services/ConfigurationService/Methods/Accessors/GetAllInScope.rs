//! # Services::ConfigurationService::Methods::Accessors::GetAllInScope: Get all configuration values in a scope
//!
//! ## Contract
//!
//! - Get all configuration values in a scope.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Get all configuration values in a scope
	pub async fn GetAllInScope(
		&self,

		scope: ConfigurationScope,
	) -> BBTreeMap<String, Value> {
		self.config
			.read()
			.map(|Config| {
				Config
					.iter()
					.filter(|(_, v)| v.Body.scope == scope)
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
		ConfigurationService::{
			Contract::ConfigurationScope::ContractConfigurationScope as ConfigurationScope,
			ServicesConfigurationService,
		},
		Service::ServicesService as Service,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
