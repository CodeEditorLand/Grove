//! # Services::ConfigurationService::Methods::Watchers::NotifyWatchers: Notify watchers of configuration changes
//!
//! ## Contract
//!
//! - Notify watchers of configuration changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Notify watchers of configuration changes
	pub(in crate::Services::ConfigurationService) async fn NotifyWatchers(
		&self,

		key: String,

		value: Value,
	) {
		let Callbacks = self
			.watchers
			.read()
			.ok()
			.and_then(|Watchers| Watchers.get(&key).cloned());

		match Callbacks {
			Some(callbacks) => {
				for callback in callbacks {
					match callback.read().await(key.clone(), value.clone()) {
						Err(e) => {
							dev_log!(
								"config",
								"warn: configuration watcher callback failed: \
								 {}",
								e
							);
						},

						Ok(_) => {},
					}
				}
			},

			None => {},
		}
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
		ConfigurationService::ServicesConfigurationService,
		Service::ServicesService as Service,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
