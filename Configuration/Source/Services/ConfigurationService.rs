//! # Services::ConfigurationService: configuration for Grove
//!
//! ## Contract
//!
//! - `Methods::Construction::New(<ConfigPath>) -> Self`: starts empty; an
//!   optional path is recorded as the `Global` scope path.
//! - `NewWithTransport(<ConfigPath>, <Transport>) -> Self`: the same service
//!   wired to a Mountain transport for `GetAsync`/`SetAsync`.
//! - `Methods::Transport::GetAsync<<T>>(<Key>) -> Result<T, String>` and
//!   `SetAsync(<Key>, <Value>) -> Result<(), String>`: forward
//!   `configuration:get` / `configuration:update` through the transport; both
//!   refuse with `Err` when no transport is wired.
//! - `Methods::Accessors::Get::get(<Key>) -> Option<Value>` and
//!   `GetWithDefault(<Key>, <Default>) -> Value`: read from the in-memory map.
//! - `Methods::Mutation::Set::set(<Key>, <Value>, <Scope>) -> Result<()>`:
//!   inserts with the current timestamp and notifies watchers for that key.
//! - `Methods::Files::LoadFromFile(<Path>, <Scope>) -> Result<()>`: refuses
//!   unreadable or unparsable JSON (mechanism: `Result` with context);
//!   non-object top-level JSON is ignored.
//! - `Methods::Files::SaveToFile(<Path>, <Scope>) -> Result<()>`: writes only
//!   the entries recorded in `<Scope>` as pretty JSON.
//! - Refuses an unparsable configuration file when `serde_json::from_str` fails
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `LoadFromValue` refuses a non-object value with an error.
//! - `remove` notifies watchers with `null` when a key was removed; `set`
//!   notifies with the new value.
//! - Watcher callback failures are logged and swallowed, not returned.
//! - `GetAsync` sends `section: null`; a sectioned read goes through
//!   `WorkspaceConfiguration` instead.
//! - `GetConfigPaths` reflects scopes recorded by `new`, `LoadFromFile` and
//!   `SaveToFile`.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `ConfigurationScope`, `ConfigurationValue`,
//!   `ConfigurationWatcherCallback`.
//! - `Methods`: `Accessors`, `Construction`, `Files`, `Mutation`, `Transport`,
//!   `Watchers`.
//! - `Service`: the `Service` trait impl.
//! - `Test`: the service tests.

pub mod Contract;

pub mod Methods;

pub mod Service;

#[cfg(test)]
mod Test;

/// Configuration service
pub struct ServicesConfigurationService {
	/// Service name
	pub(in crate::Services::ConfigurationService) name: String,

	/// Configuration data
	pub(in crate::Services::ConfigurationService) config:
		Arc<std::sync::RwLock<BBTreeMap<String, ConfigurationValueRow>>>,

	/// Configuration paths
	pub(in crate::Services::ConfigurationService) config_paths:
		Arc<std::sync::RwLock<BBTreeMap<ConfigurationScope, PathBuf>>>,

	/// Running flag
	pub(in crate::Services::ConfigurationService) running: Arc<AtomicBool>,

	/// Watchers
	pub(in crate::Services::ConfigurationService) watchers: Arc<
		std::sync::RwLock<BBTreeMap<String, Vec<ConfigurationWatcherCallback>>>,
	>,

	/// Optional Mountain transport for `GetAsync`/`SetAsync`
	pub(in crate::Services::ConfigurationService) transport:
		Option<Arc<Transport>>,
}

use std::{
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
	Services::ConfigurationService::Contract::{
		ConfigurationScope::ContractConfigurationScope as ConfigurationScope,
		ConfigurationValue::{
			ConfigurationValueRow,
			ContractConfigurationValue as ConfigurationValue,
		},
		ConfigurationWatcherCallback::ContractConfigurationWatcherCallback as ConfigurationWatcherCallback,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
