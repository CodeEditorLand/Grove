//! # VSCode::WorkspaceConfiguration: one settings section
//!
//! ## Contract
//!
//! - `new(<Section>) -> Self` / `NewWithTransport(<Section>, <Transport>) ->
//!   Self`: build a configuration handle for an optional section name.
//! - `get<<T>>(<Key>) -> Result<T, String>`: reads the cached value for the
//!   section-qualified key (`<Section>.<Key>`, else `<Key>`) and deserializes
//!   it; refuses a key not loaded into the cache.
//! - `has(<Key>) -> bool`: whether the cache holds the section-qualified key
//!   (or the bare key).
//! - `Prime(<Key>, <Value>)`: stores one value in the cache under the
//!   section-qualified key.
//! - `Refresh() -> Result<(), String>`: sends `configuration:get` with `key:
//!   null` and the section, and replaces the cache with the returned object;
//!   refuses a missing transport, a transport error or a response that is not
//!   an object.
//! - `GetAsync<<T>>(<Key>) -> Result<T, String>`: sends `configuration:get`
//!   with the key and section and deserializes the response as `T`.
//! - `update(<Key>, <Value>) -> Result<(), String>`: sends
//!   `configuration:update` as a fire-and-forget `SendNoResponse` notification,
//!   drops the cached value for the updated key (section-qualified and bare) so
//!   synchronous reads never serve a stale value, and returns `Ok(())`.
//! - `MUST` return an error from `GetAsync`, `Refresh` and `update` when no
//!   transport is wired (mechanism: `G!` with `Let_Some`).
//!
//! ## Limits
//!
//! - `get` and `has` are synchronous and consult only the in-memory cache; the
//!   cache is empty until `Refresh` or `Prime` fills it.
//! - `update` does not wait for Mountain to apply the change and discards
//!   transport errors after spawning; it invalidates the cached entry rather
//!   than writing the new value, so `get` refuses the key until `Refresh` or
//!   `Prime` reloads it.
//! - Section is optional; `None` is sent as `null` in the payload.

use std::sync::{Arc, RwLock};

use bbtree::unsync::BBTreeMap;

use serde_json;

use crate::Transport::Strategy::Transport;

/// Workspace configuration
#[derive(Debug, Clone)]
pub struct WorkspaceConfiguration {

	/// The configuration section name
	section:Option<String>,

	/// Optional transport to Mountain for live configuration calls.
	transport:Option<Arc<Transport>>,

	/// Cached values keyed by section-qualified name.
	cache:Arc<RwLock<BBTreeMap<String, serde_json::Value>>>,
}

impl WorkspaceConfiguration {

	/// Create a new workspace configuration
	///
	/// # Arguments
	///
	/// * `section` - Optional section name to retrieve
	pub fn new(section:Option<String>) -> Self {
		Self {
			cache:Arc::new(RwLock::new(BBTreeMap::new())),

			section,

			transport:None,
		}
	}

	/// Create a workspace configuration wired to a Mountain transport.
	///
	/// # Arguments
	///
	/// * `section` - Optional section name to retrieve
	/// * `transport` - Active Mountain transport
	pub fn NewWithTransport(
		section:Option<String>,

		transport:Arc<Transport>,
	) -> Self {
		Self {
			cache:Arc::new(RwLock::new(BBTreeMap::new())),

			section,

			transport:Some(transport),
		}
	}

	/// Section-qualified key: `<Section>.<Key>` when a section is set, else
	/// `<Key>`.
	fn Full_Key(&self, key:&str) -> String {
		match &self.section {
			Some(Section) if !Section.is_empty() => {
				format!("{}.{}", Section, key)
			},

			_ => key.to_string(),
		}
	}

	/// Drop any cached value for `key` (section-qualified and bare) so later
	/// synchronous reads do not serve a stale value.
	fn Invalidate(&self, key:&str) {
		let Full = self.Full_Key(key);

		if let Ok(mut Cache) = self.cache.write() {
			let _ = Cache.remove(&Full);

			if Full != key {
				let _ = Cache.remove(key);
			}
		}
	}

	/// Get a configuration value from the cache (sync); refuses a key the cache
	/// does not hold. Use `Refresh` or `Prime` to fill the cache.
	pub fn get<T:serde::de::DeserializeOwned>(
		&self,

		key:String,
	) -> Result<T, String> {
		let Full = self.Full_Key(&key);

		let Value = {
			let Cache = self
				.cache
				.read()
				.map_err(|_| "Configuration cache poisoned".to_string())?;

			Cache.get(&Full).or_else(|| Cache.get(&key)).cloned()
		};

		match Value {
			Some(Value) => {
				serde_json::from_value(Value).map_err(|e| {
					format!(
						"Configuration value for '{}' does not deserialize: {}",

						Full, e
					)
				})
			},

			None => Err(format!("Configuration key not loaded: {}", Full)),
		}
	}

	/// Store one value in the cache under the section-qualified key.
	pub fn Prime(&self, key:String, value:serde_json::Value) {
		let Full = self.Full_Key(&key);

		if let Ok(mut Cache) = self.cache.write() {
			let _ = Cache.insert(Full, value);
		}
	}

	/// Snapshot the cached section values as a JSON object.
	pub fn Snapshot(&self) -> serde_json::Value {
		let Object = self
			.cache
			.read()
			.map(|Cache| {
				Cache
					.iter()
					.map(|(Key, Value)| (Key.clone(), Value.clone()))
					.collect::<serde_json::Map<String, serde_json::Value>>()
			})
			.unwrap_or_default();

		serde_json::Value::Object(Object)
	}

	/// Fetch the whole section (or the whole configuration when no section is
	/// set) from Mountain through `configuration:get` and replace the cache.
	pub async fn Refresh(&self) -> Result<(), String> {
		let t = G!(Let_Some(&self.transport, t, {
			return Err("No transport wired".to_string());
		}));

		let msg = serde_json::json!({
			"method": "configuration:get",
			"parameters": { "key": null, "section": self.section }
		});

		let bytes = G!(serde_json::to_vec(&msg) |> Text)?;

		let response = G!(t.send(&bytes).await |> Text)?;

		let Value:serde_json::Value =
			G!(serde_json::from_slice(&response) |> Text)?;

		let Some(Object) = Value.as_object() else {
			return Err("Configuration response is not an object".to_string());
		};

		let mut Cache = self
			.cache
			.write()
			.map_err(|_| "Configuration cache poisoned".to_string())?;

		Cache.clear();

		for (Key, Value) in Object {
			let _ = Cache.insert(Key.clone(), Value.clone());
		}

		Ok(())
	}

	/// Get a configuration value via Mountain `configuration:get`; returns an
	/// error on missing transport, serialization, transport or deserialization
	/// failure.
	pub async fn GetAsync<T:serde::de::DeserializeOwned>(
		&self,

		key:String,
	) -> Result<T, String> {
		let t = G!(Let_Some(&self.transport, t, {
			return Err("No transport wired".to_string());
		}));

		let msg = serde_json::json!({
			"method": "configuration:get",
			"parameters": { "key": key, "section": self.section }
		});

		let bytes = G!(serde_json::to_vec(&msg) |> Text)?;

		let response = G!(t.send(&bytes).await |> Text)?;

		G!(serde_json::from_slice::<T>(&response) |> Text)
	}

	/// Check if a key exists in the cache (section-qualified key or bare key).
	pub fn has(&self, key:String) -> bool {
		let Full = self.Full_Key(&key);

		self.cache
			.read()
			.map(|Cache| Cache.contains_key(&Full) || Cache.contains_key(&key))
			.unwrap_or(false)
	}

	/// Update a configuration value via Mountain `configuration:update`
	/// (fire-and-forget). Returns an error when no transport is wired.
	pub async fn update(
		&self,

		key:String,

		value:serde_json::Value,
	) -> Result<(), String> {
		let t = G!(Let_Some(&self.transport, t, {
			return Err("No transport wired".to_string());
		}));

		let msg = serde_json::json!({
			"method": "configuration:update",
			"parameters": { "key": key, "section": self.section, "value": value }
		});

		let bytes = G!(serde_json::to_vec(&msg) |> Text)?;

		self.Invalidate(&key);

		let t2 = Arc::clone(t);

		tokio::spawn(async move {
			let _ = t2.SendNoResponse(&bytes).await;
		});

		Ok(())
	}
}

#[cfg(test)]
mod Test {
	use super::*;

	use crate::Transport::{IPCTransport::IPCTransport, Strategy::Transport};

	/// Build a configuration with a wired but disconnected IPC transport.
	fn Disconnected(section:Option<String>) -> WorkspaceConfiguration {
		let Transport = Transport::IPC(IPCTransport::New().unwrap());

		WorkspaceConfiguration::NewWithTransport(section, Arc::new(Transport))
	}

	/// `update` drops the cached section-qualified key so `get` and `has` stop
	/// serving the stale value.
	#[tokio::test]
	async fn test_update_invalidates_cached_key() {
		let Config = Disconnected(Some("editor".to_string()));

		Config.Prime("fontSize".to_string(), serde_json::json!(14));

		assert_eq!(Config.get::<u32>("fontSize".to_string()).unwrap(), 14);

		assert!(Config.has("fontSize".to_string()));

		Config
			.update("fontSize".to_string(), serde_json::json!(16))
			.await
			.unwrap();

		assert!(!Config.has("fontSize".to_string()));

		assert!(Config.get::<u32>("fontSize".to_string()).is_err());
	}

	/// `Invalidate` removes both the section-qualified and the bare key.
	#[test]
	fn test_invalidate_removes_full_and_bare_keys() {
		let Config = WorkspaceConfiguration::new(Some("editor".to_string()));

		Config.Prime("tabSize".to_string(), serde_json::json!(2));

		{
			let mut Cache = Config.cache.write().unwrap();

			let _ = Cache.insert("tabSize".to_string(), serde_json::json!(4));
		}

		assert!(Config.has("tabSize".to_string()));

		Config.Invalidate("tabSize");

		assert!(!Config.has("tabSize".to_string()));

		assert!(Config.get::<u32>("tabSize".to_string()).is_err());
	}

	/// `update` without a transport errors and leaves the cache untouched.
	#[tokio::test]
	async fn test_update_without_transport_keeps_cache() {
		let Config = WorkspaceConfiguration::new(Some("editor".to_string()));

		Config.Prime("fontSize".to_string(), serde_json::json!(14));

		let Err(Error) =
			Config.update("fontSize".to_string(), serde_json::json!(16)).await
		else {
			panic!("update without transport must fail");
		};

		assert!(Error.contains("No transport wired"));

		assert_eq!(Config.get::<u32>("fontSize".to_string()).unwrap(), 14);
	}
}
