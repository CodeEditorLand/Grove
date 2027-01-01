//! # Services::ConfigurationService::Methods::Mutation::Set: Set a configuration value
//!
//! ## Contract
//!
//! - Set a configuration value.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Set a configuration value
	pub async fn set(
		&self,

		key: String,

		value: Value,

		scope: ConfigurationScope,
	) -> Result<()> {
		dev_log!(
			"config",
			"Setting configuration value: {} = {:?}",
			key,
			value
		);

		let config_value = ConfigurationValueRow::From_Body(
			format!("Grove.ConfigurationValue/{key}"),
			ConfigurationValue {
				modified_at: Hosted::Time::Now_Seconds::Fn(),

				scope,

				value: value.clone(),
			},
		);

		if let Ok(mut Config) = self.config.write() {
			let _ = Config.insert(key.clone(), config_value);
		}

		// Notify watchers
		self.NotifyWatchers(key, value).await;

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
