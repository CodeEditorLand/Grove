//! # Services::ConfigurationService::Contract::ConfigurationWatcherCallback: watcher type
//!
//! ## Contract
//!
//! - `ContractConfigurationWatcherCallback`: `Arc<RwLock<dyn Fn(String, Value)
//!   -> Result<()> + Send + Sync>>`.
//!
//! ## Limits
//!
//! - Shared callback; errors are logged and swallowed by the caller.

/// Shared watcher callback invoked with the key and new value when that key
/// changes.
pub(in crate::Services::ConfigurationService) type ContractConfigurationWatcherCallback =
	Arc<RwLock<dyn Fn(String, Value) -> Result<()> + Send + Sync>>;

use std::sync::Arc;

use anyhow::Result;
use serde_json::Value;
use tokio::sync::RwLock;
