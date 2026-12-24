//! # Services::ConfigurationService::Methods::Transport::SetAsync: Update `key` to `value` through the transport (`configuration:update`);
//!
//! ## Contract
//!
//! - Update `key` to `value` through the transport (`configuration:update`);.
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
	/// Update `key` to `value` through the transport (`configuration:update`);
	/// refuses when no transport is wired.
	///
	/// # Errors
	///
	/// Returns `Err` when no transport is wired, serialisation fails or the
	/// send fails.
	pub async fn SetAsync(&self, key:&str, value:Value) -> Result<(), String> {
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
