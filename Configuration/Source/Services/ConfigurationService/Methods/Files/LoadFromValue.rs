//! # Services::ConfigurationService::Methods::Files::LoadFromValue: Load configuration from a value
//!
//! ## Contract
//!
//! - Load configuration from a value.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Load configuration from a value
	pub async fn LoadFromValue(
		&self,

		value: Value,

		scope: ConfigurationScope,
	) -> Result<()> {
		match value {
			Value::Object(object) => {
				let now = Hosted::Time::Now_Seconds::Fn();

				if let Ok(mut Config) = self.config.write() {
					for (key, val) in object {
						let Row = ConfigurationValueRow::From_Body(
							format!("Grove.ConfigurationValue/{key}"),
							ConfigurationValue {
								modified_at: now,
								scope,
								value: val,
							},
						);

						let _ = Config.insert(key, Row);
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
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
};

use anyhow::{Context, Result};
use serde_json::Value;
use tokio::sync::RwLock;

use crate::{
	Services::{
		ConfigurationService::{
			Contract::{
				ConfigurationScope::ContractConfigurationScope as ConfigurationScope,
				ConfigurationValue::{
					ConfigurationValueRow,
					ContractConfigurationValue as ConfigurationValue,
				},
			},
			ServicesConfigurationService,
		},
		Service::ServicesService as Service,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
