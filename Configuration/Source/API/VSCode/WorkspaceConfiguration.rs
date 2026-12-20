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
//!   `configuration:update` as a fire-and-forget `SendNoResponse` notification
//!   and returns `Ok(())`.
//! - `MUST` return an error from `GetAsync`, `Refresh` and `update` when no
//!   transport is wired (mechanism: `G!` with `Let_Some`).
//!
//! ## Limits
//!
//! - `get` and `has` are synchronous and consult only the in-memory cache; the
//!   cache is empty until `Refresh` or `Prime` fills it.
//! - `update` does not wait for Mountain to apply the change and discards
//!   transport errors after spawning.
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

		let t2 = Arc::clone(t);

		tokio::spawn(async move {
			let _ = t2.SendNoResponse(&bytes).await;
		});

		Ok(())
	}
}
