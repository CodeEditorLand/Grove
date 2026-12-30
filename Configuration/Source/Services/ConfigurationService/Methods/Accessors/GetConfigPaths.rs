//! # Services::ConfigurationService::Methods::Accessors::GetConfigPaths: Get configuration paths
//!
//! ## Contract
//!
//! - Get configuration paths.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Get configuration paths
	pub async fn GetConfigPaths(&self) -> HashMap<ConfigurationScope, PathBuf> {
		self.config_paths
			.read()
			.map(|Paths| Paths.iter().map(|(k, v)| (*k, v.clone())).collect())
			.unwrap_or_default()
	}
}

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
	Services::{
		ConfigurationService::{
			Contract::ConfigurationScope::Enum as ConfigurationScope,
			Struct,
		},
		Service::Trait as Service,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
