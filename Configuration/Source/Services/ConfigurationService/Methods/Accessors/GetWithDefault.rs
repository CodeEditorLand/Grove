//! # Services::ConfigurationService::Methods::Accessors::GetWithDefault: Get a configuration value with a default
//!
//! ## Contract
//!
//! - Get a configuration value with a default.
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
	/// Get a configuration value with a default
	pub async fn GetWithDefault(&self, key:&str, default:Value) -> Value {
		self.get(key).await.unwrap_or(default)
	}
}
