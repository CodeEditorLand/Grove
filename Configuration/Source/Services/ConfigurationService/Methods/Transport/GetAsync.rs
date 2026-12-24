//! # Services::ConfigurationService::Methods::Transport::GetAsync: Read `key` through the transport (`configuration:get`); refuses when
//!
//! ## Contract
//!
//! - Read `key` through the transport (`configuration:get`); refuses when.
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
	/// Read `key` through the transport (`configuration:get`); refuses when
	/// no transport is wired or the reply does not parse.
	///
	/// # Errors
	///
	/// Returns `Err` when no transport is wired, serialisation fails, the
	/// send fails or the reply does not deserialise as `T`.
	pub async fn GetAsync<T:serde::de::DeserializeOwned>(
		&self,

		key:&str,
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
