//! # Services::ConfigurationService::Methods::Files::LoadFromValue: Load configuration from a value
//!
//! ## Contract
//!
//! - Load configuration from a value.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

impl Struct {
	/// Load configuration from a value
	pub async fn LoadFromValue(
		&self,

		value:Value,

		scope:ConfigurationScope,
	) -> Result<()> {
		match value {
			Value::Object(object) => {
				let now = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|d| d.as_secs())
					.unwrap_or(0);

				if let Ok(mut Config) = self.config.write() {
					for (key, val) in object {
						let _ = Config.insert(
							key,
							ConfigurationValue {
								modified_at:now,
								scope,
								value:val,
							},
						);
					}
				}
			},

			_ => {
				return Err(anyhow::anyhow!(
					"Configuration value must be a JSON object"
				));
			},
		}

		Ok(())
	}
}
