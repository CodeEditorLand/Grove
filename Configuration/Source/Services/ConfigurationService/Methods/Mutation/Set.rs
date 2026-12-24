//! # Services::ConfigurationService::Methods::Mutation::Set: Set a configuration value
//!
//! ## Contract
//!
//! - Set a configuration value.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Set a configuration value
	pub async fn set(
		&self,

		key:String,

		value:Value,

		scope:ConfigurationScope,
	) -> Result<()> {
		dev_log!(
			"config",
			"Setting configuration value: {} = {:?}",
			key,
			value
		);

		let config_value = ConfigurationValue {
			modified_at:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),

			scope,

			value:value.clone(),
		};

		if let Ok(mut Config) = self.config.write() {
			let _ = Config.insert(key.clone(), config_value);
		}

		// Notify watchers
		self.NotifyWatchers(key, value).await;

		Ok(())
	}
}

use crate::Services::ConfigurationService::Struct;

use crate::Services::ConfigurationService::Contract::ConfigurationScope::Enum as ConfigurationScope;
use crate::Services::ConfigurationService::Contract::ConfigurationValue::Struct as ConfigurationValue;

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
