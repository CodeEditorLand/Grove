//! # Services::ConfigurationService: configuration for Grove
//!
//! ## Contract
//!
//! - `ConfigurationServiceImpl::new(<ConfigPath>) -> Self`: starts empty; an
//!   optional path is recorded as the `Global` scope path.
//! - `NewWithTransport(<ConfigPath>, <Transport>) -> Self`: the same service
//!   wired to a Mountain transport for `GetAsync`/`SetAsync`.
//! - `GetAsync<<T>>(<Key>) -> Result<T, String>` and `SetAsync(<Key>, <Value>)
//!   -> Result<(), String>`: forward `configuration:get` /
//!   `configuration:update` through the transport; both refuse with `Err` when
//!   no transport is wired.
//! - `get(<Key>) -> Option<Value>` and `GetWithDefault(<Key>, <Default>) ->
//!   Value`: read from the in-memory map.
//! - `set(<Key>, <Value>, <Scope>) -> Result<()>`: inserts with the current
//!   timestamp and notifies watchers for that key.
//! - `LoadFromFile(<Path>, <Scope>) -> Result<()>`: refuses unreadable or
//!   unparsable JSON (mechanism: `Result` with context); non-object top-level
//!   JSON is ignored.
//! - `SaveToFile(<Path>, <Scope>) -> Result<()>`: writes only the entries
//!   recorded in `<Scope>` as pretty JSON.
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
	Transport::Strategy::Transport,
	dev_log,
};

/// Configuration scope
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConfigurationScope {

	/// Global configuration
	Global,

	/// Workspace configuration
	Workspace,

	/// Extension-specific configuration
	Extension,
}

/// Configuration value
#[derive(Debug, Clone)]
pub struct ConfigurationValue {

	/// Value
	pub value:Value,

	/// Scope
	pub scope:ConfigurationScope,

	/// Timestamp of last modification
	pub modified_at:u64,
}

/// Configuration service
pub struct ConfigurationServiceImpl {

	/// Service name
	name:String,

	/// Configuration data
	config:Arc<std::sync::RwLock<BBTreeMap<String, ConfigurationValue>>>,

	/// Configuration paths
	config_paths:Arc<std::sync::RwLock<BBTreeMap<ConfigurationScope, PathBuf>>>,

	/// Running flag
	running:Arc<AtomicBool>,

	/// Watchers
	watchers: Arc<
		std::sync::RwLock<BBTreeMap<String, Vec<ConfigurationWatcherCallback>>>,

	>,

	/// Optional Mountain transport for `GetAsync`/`SetAsync`
	transport:Option<Arc<Transport>>,
}

/// Shared watcher callback invoked with the key and new value when that key
/// changes.
type ConfigurationWatcherCallback =
	Arc<RwLock<dyn Fn(String, Value) -> Result<()> + Send + Sync>>;

impl ConfigurationServiceImpl {

	/// Create a new configuration service
	pub fn new(config_path:Option<PathBuf>) -> Self {
		let mut config_paths:BBTreeMap<ConfigurationScope, PathBuf> =
			BBTreeMap::new();

		match config_path {
			Some(path) => {
				let _ = config_paths.insert(ConfigurationScope::Global, path);
			},

			None => {},
		}

		Self {
			config:Arc::new(std::sync::RwLock::new(BBTreeMap::new())),

			config_paths:Arc::new(std::sync::RwLock::new(config_paths)),

			name:"ConfigurationService".to_string(),

			running:Arc::new(AtomicBool::new(false)),

			transport:None,

			watchers:Arc::new(std::sync::RwLock::new(BBTreeMap::new())),
		}
	}

	/// Create a configuration service wired to a Mountain transport;
	/// `GetAsync` and `SetAsync` then forward to Mountain.
	pub fn NewWithTransport(
		config_path:Option<PathBuf>,

		transport:Arc<Transport>,
	) -> Self {
		let mut Service = Self::new(config_path);

		Service.transport = Some(transport);

		Service
	}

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

		let Message = serde_json::json!({
			"method": "configuration:get",
			"parameters": { "key": key, "section": Value::Null }
		});

		let Bytes = serde_json::to_vec(&Message)
			.map_err(|e| format!("configuration:get serialise: {}", e))?;

		let Response = Transport
			.send(&Bytes)
			.await
			.map_err(|e| format!("configuration:get send: {}", e))?;

		serde_json::from_slice::<T>(&Response)
			.map_err(|e| format!("configuration:get parse: {}", e))
	}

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

		let Message = serde_json::json!({
			"method": "configuration:update",
			"parameters": { "key": key, "section": Value::Null, "value": value }
		});

		let Bytes = serde_json::to_vec(&Message)
			.map_err(|e| format!("configuration:update serialise: {}", e))?;

		Transport
			.send(&Bytes)
			.await
			.map_err(|e| format!("configuration:update send: {}", e))?;

		Ok(())
	}

	/// Get a configuration value
	pub async fn get(&self, key:&str) -> Option<Value> {
		dev_log!("config", "Getting configuration value: {}", key);

		self.config
			.read()
			.ok()
			.and_then(|Config| Config.get(key).map(|v| v.value.clone()))
	}

	/// Get a configuration value with a default
	pub async fn GetWithDefault(&self, key:&str, default:Value) -> Value {
		self.get(key).await.unwrap_or(default)
	}

	/// Set a configuration value
	pub async fn set(
		&self,

		key:String,

		value:Value,

		scope:ConfigurationScope,
	) -> Result<()> {
		dev_log!(
			"config",

			"Setting configuration value: {} = {:?}",

			key,

			value
		);

		let now = std::time::SystemTime::now()
			.duration_since(std::time::UNIX_EPOCH)
			.map(|d| d.as_secs())
			.unwrap_or(0);

		let config_value =
			ConfigurationValue { modified_at:now, scope, value:value.clone() };

		if let Ok(mut Config) = self.config.write() {
			let _ = Config.insert(key.clone(), config_value);
		}

		// Notify watchers
		self.NotifyWatchers(key, value).await;

		Ok(())
	}

	/// Remove a configuration value
	pub async fn remove(&self, key:String) -> Result<bool> {
		dev_log!("config", "Removing configuration value: {}", key);

		let removed = self
			.config
			.write()
			.map(|mut Config| Config.remove(&key).is_some())
			.unwrap_or(false);

		if removed {
			self.NotifyWatchers(key, Value::Null).await;
		}

		Ok(removed)
	}

	/// Get all configuration values
	pub async fn GetAll(&self) -> HashMap<String, Value> {
		self.config
			.read()
			.map(|Config| {
				Config
					.iter()
					.map(|(k, v)| (k.clone(), v.value.clone()))
					.collect()
			})
			.unwrap_or_default()
	}

	/// Get all configuration values in a scope
	pub async fn GetAllInScope(
		&self,

		scope:ConfigurationScope,
	) -> HashMap<String, Value> {
		self.config
			.read()
			.map(|Config| {
				Config
					.iter()
					.filter(|(_, v)| v.scope == scope)
					.map(|(k, v)| (k.clone(), v.value.clone()))
					.collect()
			})
			.unwrap_or_default()
	}

	/// Load configuration from a file
	pub async fn LoadFromFile(
		&self,

		path:&Path,

		scope:ConfigurationScope,
	) -> Result<()> {
		dev_log!("config", "Loading configuration from: {:?}", path);

		let content = tokio::fs::read_to_string(path)
			.await
			.context("Failed to read configuration file")?;

		let config:Value = serde_json::from_str(&content)
			.context("Failed to parse configuration file")?;

		self.LoadFromValue(config, scope).await?;

		// Store path for future reference
		if let Ok(mut Paths) = self.config_paths.write() {
			let _ = Paths.insert(scope, path.to_path_buf());
		}

		dev_log!("config", "Configuration loaded successfully");

		Ok(())
	}

	/// Load configuration from a value
	pub async fn LoadFromValue(
		&self,

		value:Value,

		scope:ConfigurationScope,
	) -> Result<()> {
		match value {
			Value::Object(object) => {
				let now = std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|d| d.as_secs())
					.unwrap_or(0);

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

	/// Save configuration to a file
	pub async fn SaveToFile(
		&self,

		path:&Path,

		scope:ConfigurationScope,
	) -> Result<()> {
		dev_log!("config", "Saving configuration to: {:?}", path);

		let config = self.GetAllInScope(scope).await;

		let config_value =
			Value::Object(config.into_iter().map(|(k, v)| (k, v)).collect());

		let content = serde_json::to_string_pretty(&config_value)
			.context("Failed to serialize configuration")?;

		tokio::fs::write(path, content)
			.await
			.context("Failed to write configuration file")?;

		if let Ok(mut Paths) = self.config_paths.write() {
			let _ = Paths.insert(scope, path.to_path_buf());
		}

		dev_log!("config", "Configuration saved successfully");

		Ok(())
	}

	/// Register a configuration watcher
	pub async fn RegisterWatcher<F>(&self, key:String, callback:F)

	where
		F: Fn(String, Value) -> Result<()> + Send + Sync + 'static, {
		let key_clone = key.clone();

		if let Ok(mut Watchers) = self.watchers.write() {
			Watchers
				.entry(key)
				.or_default()
				.push(Arc::new(RwLock::new(callback)));
		}

		dev_log!(
			"config",

			"Registered configuration watcher for: {}",

			key_clone
		);
	}

	/// Unregister a configuration watcher
	pub async fn UnregisterWatcher(&self, key:String) -> Result<bool> {
		let removed = self
			.watchers
			.write()
			.map(|mut Watchers| Watchers.remove(&key).is_some())
			.unwrap_or(false);

		Ok(removed)
	}

	/// Notify watchers of configuration changes
	async fn NotifyWatchers(&self, key:String, value:Value) {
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

	/// Get configuration paths
	pub async fn GetConfigPaths(&self) -> HashMap<ConfigurationScope, PathBuf> {
		self.config_paths
			.read()
			.map(|Paths| Paths.iter().map(|(k, v)| (*k, v.clone())).collect())
			.unwrap_or_default()
	}
}

impl Service for ConfigurationServiceImpl {

	fn name(&self) -> &str { &self.name }

	async fn start(&self) -> Result<()> {
		dev_log!("config", "Starting configuration service");

		self.running.store(true, Ordering::Release);

		dev_log!("config", "Configuration service started");

		Ok(())
	}

	async fn stop(&self) -> Result<()> {
		dev_log!("config", "Stopping configuration service");

		self.running.store(false, Ordering::Release);

		dev_log!("config", "Configuration service stopped");

		Ok(())
	}

	async fn IsRunning(&self) -> bool { self.running.load(Ordering::Acquire) }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[tokio::test]
	async fn test_configuration_service_basic() {
		let service = ConfigurationServiceImpl::new(None);

		let _:anyhow::Result<()> = service.start().await;

		// Test setting and getting
		let _:anyhow::Result<()> = service
			.set(
				"test.key".to_string(),

				serde_json::json!("test-value"),

				ConfigurationScope::Global,
			)
			.await;

		let value = service.get("test.key").await;

		assert_eq!(value, Some(serde_json::json!("test-value")));

		let _:anyhow::Result<()> = service.stop().await;
	}

	#[tokio::test]
	async fn test_get_with_default() {
		let service = ConfigurationServiceImpl::new(None);

		let default = serde_json::json!("default-value");

		let value =
			service.GetWithDefault("nonexistent.key", default.clone()).await;

		assert_eq!(value, default);
	}

	#[tokio::test]
	async fn test_get_all_in_scope() {
		let service = ConfigurationServiceImpl::new(None);

		let _:anyhow::Result<()> = service
			.set(
				"key1".to_string(),

				serde_json::json!("value1"),

				ConfigurationScope::Global,
			)
			.await;

		let _:anyhow::Result<()> = service
			.set(
				"key2".to_string(),

				serde_json::json!("value2"),

				ConfigurationScope::Workspace,
			)
			.await;

		let global_values =
			service.GetAllInScope(ConfigurationScope::Global).await;

		assert_eq!(global_values.len(), 1);

		assert_eq!(
			global_values.get("key1"),

			Some(&serde_json::json!("value1"))
		);
	}

	#[test]
	fn test_configuration_scope() {
		let global = ConfigurationScope::Global;

		assert_eq!(global, ConfigurationScope::Global);

		assert_ne!(global, ConfigurationScope::Workspace);

		assert_ne!(global, ConfigurationScope::Extension);
	}
}
