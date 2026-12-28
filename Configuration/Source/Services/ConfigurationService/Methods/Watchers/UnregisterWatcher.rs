//! # Services::ConfigurationService::Methods::Watchers::UnregisterWatcher: Unregister a configuration watcher
//!
//! ## Contract
//!
//! - Unregister a configuration watcher.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Unregister a configuration watcher
	pub async fn UnregisterWatcher(&self, key:String) -> Result<bool> {
		Ok(self
			.watchers
			.write()
			.map(|mut Watchers| Watchers.remove(&key).is_some())
			.unwrap_or(false))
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
	Services::{ConfigurationService::Struct, Service::Trait as Service},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
