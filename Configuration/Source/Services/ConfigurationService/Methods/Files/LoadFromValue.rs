//! # Services::ConfigurationService::Methods::Files::LoadFromValue: Load configuration from a value
//!
//! ## Contract
//!
//! - Load configuration from a value.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Load configuration from a value
	pub async fn LoadFromValue(
		&self,

		value:Value,

		scope:ConfigurationScope,
	) -> Result<()> {
		match value {
			Value::Object(object) => {
				let now = Hosted::Time::Now_Seconds::Fn();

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
			Contract::{
				ConfigurationScope::Enum as ConfigurationScope,
				ConfigurationValue::Struct as ConfigurationValue,
			},
			Struct,
		},
		Service::Trait as Service,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
