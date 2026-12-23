//! # VSCode::DebugNamespace: the `debug` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `RegisterDebugConfigurationProvider(<Type>) -> Disposable`: stores a
//!   registration under `"debug"` with `<Type>` as selector, forwards a
//!   `debug.registerDebugConfigurationProvider` notification (`{extension_id,
//!   handle, type}`) when a transport is wired, and returns a `Disposable` that
//!   removes it and forwards `debug.unregisterDebugConfigurationProvider`
//!   (`{extension_id, handle}`).
//! - `StartDebugging(<Config>) -> Result<(), String>`: forwards
//!   `debug.startDebugging` (`{config}`) through the transport; refuses with
//!   `Err` when no transport is wired (mechanism: `Result`).
//! - `StopDebugging() -> Result<(), String>`: forwards `debug.stopDebugging`;
//!   refuses with `Err` when no transport is wired.
//! - `RegisterDebugAdapterDescriptorFactory(<Type>) -> Disposable` and
//!   `RegisterDebugAdapterTrackerFactory(<Type>) -> Disposable`: register the
//!   adapter factories and forward their lifecycle notifications.
//! - `ActiveDebugSession`, `ActiveDebugConsole`, `ActiveStackItem`,
//!   `Breakpoints` and `AsDebugSourceUri`: round-trip the matching `debug:*`
//!   request and refuse when no transport is wired.
//! - `AddBreakpoints(<Breakpoints>)` and `RemoveBreakpoints(<Breakpoints>)`:
//!   update the local breakpoint registry and, when a transport is wired,
//!   forward `debug:addBreakpoints` / `debug:removeBreakpoints`. Breakpoints
//!   are keyed by `id` when present, otherwise by their JSON value.
//! - `Breakpoints()` reads `debug:breakpoints` when the host answers, and
//!   falls back to the local breakpoint registry when no transport is wired
//!   or the host request fails.
//! - `OnDidStartDebugSession`, `OnDidTerminateDebugSession`,
//!   `OnDidChangeActiveDebugSession`, `OnDidChangeBreakpoints`,
//!   `OnDidReceiveDebugSessionCustomEvent` and `OnDidChangeActiveStackItem`:
//!   register event subscriptions and forward their lifecycle notifications.
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the provider object to Mountain, only the debug type string.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track debug sessions; it only forwards requests.
//! - Breakpoint state is in-memory only and is not persisted across host
//!   restarts; local additions are not reconciled with a host reply beyond
//!   replacing the returned list.

use std::sync::Arc;
use std::sync::RwLock;

use serde_json;

use crate::{Transport::Strategy::Transport, dev_log};
use super::{Disposable::Disposable, ProviderStore::ProviderStore};

/// Debug namespace - the `vscode.debug` surface.
#[derive(Debug)]
pub struct DebugNamespace {
	/// Active debug configuration provider registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,

	/// Locally tracked breakpoints (the fallback for `Breakpoints()` and the
	/// immediate state for add/remove before the host echoes).
	breakpoints:Arc<RwLock<Vec<serde_json::Value>>>,
}

impl Clone for DebugNamespace {
	fn clone(&self) -> Self {
		Self {
			breakpoints:Arc::clone(&self.breakpoints),

			store:Arc::clone(&self.store),

			transport:self.transport.clone(),
		}
	}
}

impl DebugNamespace {
	/// Create a new DebugNamespace instance (local storage only).
	pub fn new() -> Self {
		Self {
			breakpoints:Arc::new(RwLock::new(Vec::new())),

			store:Arc::new(ProviderStore::default()),

			transport:None,
		}
	}

	/// Create a new DebugNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			breakpoints:Arc::new(RwLock::new(Vec::new())),

			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active debug configuration provider
	/// registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Register a debug configuration provider for `Type`; returns a
	/// `Disposable` that removes the registration and forwards the
	/// unregistration.
	pub fn RegisterDebugConfigurationProvider(&self, Type:&str) -> Disposable {
		super::Registration::Register_Type(
			&self.store,
			&self.transport,
			"debug",
			Type,
			"debug.registerDebugConfigurationProvider",
			"debug.unregisterDebugConfigurationProvider",
			"DebugNamespace",
			"registered debug provider",
			"disposed debug provider",
		)
	}

	/// Register a debug adapter descriptor factory for `Type`.
	pub fn RegisterDebugAdapterDescriptorFactory(
		&self,
		Type:&str,
	) -> Disposable {
		super::Registration::Register_Type(
			&self.store,
			&self.transport,
			"debugAdapterDescriptorFactory",
			Type,
			"debug.registerDebugAdapterDescriptorFactory",
			"debug.unregisterDebugAdapterDescriptorFactory",
			"DebugNamespace",
			"registered debug adapter descriptor factory",
			"unregistered debug adapter descriptor factory",
		)
	}

	/// Register a debug adapter tracker factory for `Type`.
	pub fn RegisterDebugAdapterTrackerFactory(&self, Type:&str) -> Disposable {
		super::Registration::Register_Type(
			&self.store,
			&self.transport,
			"debugAdapterTrackerFactory",
			Type,
			"debug.registerDebugAdapterTrackerFactory",
			"debug.unregisterDebugAdapterTrackerFactory",
			"DebugNamespace",
			"registered debug adapter tracker factory",
			"unregistered debug adapter tracker factory",
		)
	}

	/// Send one `debug:*` request and parse its JSON reply.
	async fn Request(
		&self,

		Method:&str,

		Parameters:serde_json::Value,
	) -> Result<Option<serde_json::Value>, String> {
		let Some(Transport) = &self.transport else {
			return Err(format!("{} requires a transport", Method));
		};

		let Message = serde_json::json!({
			"method": Method,
			"parameters": Parameters,
		});

		let Bytes = serde_json::to_vec(&Message)
			.map_err(|e| format!("{} serialise: {}", Method, e))?;

		let Response = Transport
			.send(&Bytes)
			.await
			.map_err(|e| format!("{} send: {}", Method, e))?;

		let Value:serde_json::Value = serde_json::from_slice(&Response)
			.map_err(|e| format!("{} parse: {}", Method, e))?;

		if Value.is_null() { Ok(None) } else { Ok(Some(Value)) }
	}

	/// Get the active debug session.
	pub async fn ActiveDebugSession(
		&self,
	) -> Result<Option<serde_json::Value>, String> {
		self.Request("debug:activeDebugSession", serde_json::json!({})).await
	}

	/// Get the active debug console.
	pub async fn ActiveDebugConsole(
		&self,
	) -> Result<Option<serde_json::Value>, String> {
		self.Request("debug:activeDebugConsole", serde_json::json!({})).await
	}

	/// Get the active debug stack item.
	pub async fn ActiveStackItem(
		&self,
	) -> Result<Option<serde_json::Value>, String> {
		self.Request("debug:activeStackItem", serde_json::json!({})).await
	}

	/// Get the current breakpoints.
	pub async fn Breakpoints(&self) -> Result<Vec<serde_json::Value>, String> {
		match self.Request("debug:breakpoints", serde_json::json!({})).await {
			Ok(Some(serde_json::Value::Array(Items))) => Ok(Items),

			Ok(Some(serde_json::Value::Object(Object))) => {
				Ok(Object
					.get("breakpoints")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			_ => Ok(self.LocalBreakpoints()),
		}
	}

	/// Snapshot the locally tracked breakpoints.
	pub fn LocalBreakpoints(&self) -> Vec<serde_json::Value> {
		self.breakpoints
			.read()
			.map(|Breakpoints| Breakpoints.clone())
			.unwrap_or_default()
	}

	/// Key a breakpoint by `id` when present, else by its canonical JSON.
	fn Breakpoint_Key(Breakpoint:&serde_json::Value) -> String {
		Breakpoint
			.get("id")
			.and_then(serde_json::Value::as_str)
			.map(|ID| format!("id:{}", ID))
			.unwrap_or_else(|| format!("json:{}", Breakpoint))
	}

	/// Insert or replace breakpoints in the local registry.
	fn StoreBreakpoints(&self, Breakpoints:&[serde_json::Value]) {
		let Ok(mut Local) = self.breakpoints.write() else {
			return;
		};

		for Breakpoint in Breakpoints {
			let Key = Self::Breakpoint_Key(Breakpoint);

			if let Some(Existing) = Local
				.iter_mut()
				.find(|Existing| Self::Breakpoint_Key(*Existing) == Key)
			{
				*Existing = Breakpoint.clone();
			} else {
				Local.push(Breakpoint.clone());
			}
		}
	}

	/// Remove breakpoints from the local registry by id or exact value.
	fn RemoveLocalBreakpoints(&self, Breakpoints:&[serde_json::Value]) {
		let Ok(mut Local) = self.breakpoints.write() else {
			return;
		};

		for Breakpoint in Breakpoints {
			let Key = Self::Breakpoint_Key(Breakpoint);

			Local.retain(|Existing| {
				Self::Breakpoint_Key(Existing) != Key && Existing != Breakpoint
			});
		}
	}

	/// Convert a debug source to a URI.
	pub async fn AsDebugSourceUri(
		&self,

		Source:serde_json::Value,
	) -> Result<Option<String>, String> {
		match self
			.Request(
				"debug:asDebugSourceUri",
				serde_json::json!({ "source": Source }),
			)
			.await?
		{
			Some(serde_json::Value::String(Uri)) => Ok(Some(Uri)),

			Some(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("uri")
					.or_else(|| Object.get("path"))
					.and_then(serde_json::Value::as_str)
					.map(String::from))
			},

			_ => Ok(None),
		}
	}

	/// Add breakpoints.
	pub fn AddBreakpoints(
		&self,

		Breakpoints:Vec<serde_json::Value>,
	) -> Result<(), String> {
		self.StoreBreakpoints(&Breakpoints);

		if self.transport.is_some() {
			self.Forward(
				"debug:addBreakpoints",
				"breakpoints",
				serde_json::json!(Breakpoints),
			)?;
		}

		Ok(())
	}

	/// Remove breakpoints.
	pub fn RemoveBreakpoints(
		&self,

		Breakpoints:Vec<serde_json::Value>,
	) -> Result<(), String> {
		self.RemoveLocalBreakpoints(&Breakpoints);

		if self.transport.is_some() {
			self.Forward(
				"debug:removeBreakpoints",
				"breakpoints",
				serde_json::json!(Breakpoints),
			)?;
		}

		Ok(())
	}

	/// Register one `debug.<event>` subscription.
	fn Subscribe(&self, Event:&str) -> Disposable {
		let Method = format!("debug.{}", Event);

		super::Registration::Register(
			&self.store,
			&self.transport,
			"debugEvent",
			Event,
			"",
			&Method,
			"debug.unregisterEvent",
			"DebugNamespace",
			"subscribed to debug event",
			"unsubscribed from debug event",
		)
	}

	/// Subscribe to debug-session starts.
	pub fn OnDidStartDebugSession(&self) -> Disposable {
		self.Subscribe("onDidStartDebugSession")
	}

	/// Subscribe to debug-session terminations.
	pub fn OnDidTerminateDebugSession(&self) -> Disposable {
		self.Subscribe("onDidTerminateDebugSession")
	}

	/// Subscribe to active debug-session changes.
	pub fn OnDidChangeActiveDebugSession(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveDebugSession")
	}

	/// Subscribe to breakpoint changes.
	pub fn OnDidChangeBreakpoints(&self) -> Disposable {
		self.Subscribe("onDidChangeBreakpoints")
	}

	/// Subscribe to custom debug-session events.
	pub fn OnDidReceiveDebugSessionCustomEvent(&self) -> Disposable {
		self.Subscribe("onDidReceiveDebugSessionCustomEvent")
	}

	/// Subscribe to active stack-item changes.
	pub fn OnDidChangeActiveStackItem(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveStackItem")
	}

	/// Ask Mountain to start debugging with `Config`; refuses when no
	/// transport is wired.
	///
	/// # Errors
	///
	/// Returns `Err` when no transport is wired or the request cannot be
	/// serialised.
	pub fn StartDebugging(
		&self,

		Config:serde_json::Value,
	) -> Result<(), String> {
		self.Forward("debug.startDebugging", "config", Config)
	}

	/// Ask Mountain to stop debugging; refuses when no transport is wired.
	///
	/// # Errors
	///
	/// Returns `Err` when no transport is wired.
	pub fn StopDebugging(&self) -> Result<(), String> {
		self.Forward("debug.stopDebugging", "config", serde_json::Value::Null)
	}

	/// Forward one `method` notification with `Key`/`Value` parameters.
	fn Forward(
		&self,

		Method:&str,

		Key:&str,

		Value:serde_json::Value,
	) -> Result<(), String> {
		let Some(Transport) = &self.transport else {
			return Err(format!("{} requires a transport", Method));
		};

		let mut Parameters = serde_json::Map::new();

		let _ = Parameters.insert(Key.to_string(), Value);

		let _ = Parameters.insert(
			"extension_id".to_string(),
			serde_json::json!("grove-extension"),
		);

		let Notification = serde_json::json!({
			"method": Method,
			"parameters": Parameters,
		});

		let Bytes = serde_json::to_vec(&Notification)
			.map_err(|e| format!("{} serialise: {}", Method, e))?;

		let TransportClone = Arc::clone(Transport);

		if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
			Runtime.spawn(async move {
				let _ = TransportClone.SendNoResponse(&Bytes).await;
			});
		}

		Ok(())
	}
}

impl Default for DebugNamespace {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RegisterDebugProviderStoresAndDisposes() {
		let Namespace = DebugNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Handle = Namespace.RegisterDebugConfigurationProvider("node");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Handle.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}

	#[test]
	fn StartAndStopDebuggingWithoutTransportRefuse() {
		let Namespace = DebugNamespace::new();

		assert!(
			Namespace
				.StartDebugging(serde_json::json!({ "type": "node" }))
				.is_err()
		);

		assert!(Namespace.StopDebugging().is_err());
	}
}
