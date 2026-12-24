//! # Services::ConfigurationService::Methods::Accessors::Get: Get a configuration value
//!
//! ## Contract
//!
//! - Get a configuration value.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Services::ConfigurationService::Struct;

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
	/// Get a configuration value
	pub async fn get(&self, key:&str) -> Option<Value> {
		dev_log!("config", "Getting configuration value: {}", key);

		self.config
			.read()
			.ok()
			.and_then(|Config| Config.get(key).map(|v| v.value.clone()))
	}
}
