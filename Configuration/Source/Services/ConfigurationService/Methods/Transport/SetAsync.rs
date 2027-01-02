//! # Services::ConfigurationService::Methods::Transport::SetAsync: update `key` to `value` through the transport (`configuration:update`); refuses when no transport is wired
//!
//! ## Contract
//!
//! - update `key` to `value` through the transport (`configuration:update`);
//!   refuses when no transport is wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Update `key` to `value` through the transport (`configuration:update`);
	/// refuses when no transport is wired.
	///
	/// # Errors
	///
	/// Returns `Err` when no transport is wired, serialisation fails or the
	/// send fails.
	pub async fn SetAsync(
		&self,

		key: &str,

		value: Value,
	) -> Result<(), String> {
		let Some(Transport) = &self.transport else {
			return Err("No transport wired".to_string());
		};

		Transport
			.send(
				&serde_json::to_vec(&serde_json::json!({
					"method": "configuration:update",
					"parameters": { "key": key, "section": Value::Null, "value": value }
				}))
				.map_err(|e| {
					format!("configuration:update serialise: {}", e)
				})?,
			)
			.await
			.map_err(|e| format!("configuration:update send: {}", e))?;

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
		ConfigurationService::ServicesConfigurationService,
		Service::ServicesService as Service,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
