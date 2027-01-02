//! # Services::ConfigurationService::Methods::Transport::GetAsync: read `key` through the transport (`configuration:get`); refuses when no transport is wired or the reply does not parse
//!
//! ## Contract
//!
//! - read `key` through the transport (`configuration:get`); refuses when no
//!   transport is wired or the reply does not parse.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl ServicesConfigurationService {
	/// Read `key` through the transport (`configuration:get`); refuses when
	/// no transport is wired or the reply does not parse.
	///
	/// # Errors
	///
	/// Returns `Err` when no transport is wired, serialisation fails, the
	/// send fails or the reply does not deserialise as `T`.
	pub async fn GetAsync<T: serde::de::DeserializeOwned>(
		&self,

		key: &str,
	) -> Result<T, String> {
		let Some(Transport) = &self.transport else {
			return Err("No transport wired".to_string());
		};

		serde_json::from_slice::<T>(
			&Transport
				.send(
					&serde_json::to_vec(&serde_json::json!({
						"method": "configuration:get",
						"parameters": { "key": key, "section": Value::Null }
					}))
					.map_err(|e| {
						format!("configuration:get serialise: {}", e)
					})?,
				)
				.await
				.map_err(|e| format!("configuration:get send: {}", e))?,
		)
		.map_err(|e| format!("configuration:get parse: {}", e))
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
