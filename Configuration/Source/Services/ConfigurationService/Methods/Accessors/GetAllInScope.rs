//! # Services::ConfigurationService::Methods::Accessors::GetAllInScope: Get all configuration values in a scope
//!
//! ## Contract
//!
//! - Get all configuration values in a scope.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Services::ConfigurationService::Struct;

use crate::Services::ConfigurationService::Contract::ConfigurationScope::Enum as ConfigurationScope;

use std::{
	collections::HashMap,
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
	Services::Service::Trait as Service,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};

impl Struct {
	/// Get all configuration values in a scope
	pub async fn GetAllInScope(
		&self,

		scope:ConfigurationScope,
	) -> HashMap<String, Value> {
		self.config
			.read()
			.map(|Config| {
				Config
					.iter()
					.filter(|(_, v)| v.scope == scope)
					.map(|(k, v)| (k.clone(), v.value.clone()))
					.collect()
			})
			.unwrap_or_default()
	}
}
