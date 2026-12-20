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
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the provider object to Mountain, only the debug type string.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track debug sessions; it only forwards requests.

use std::sync::Arc;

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
}

impl Clone for DebugNamespace {

	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl DebugNamespace {

	/// Create a new DebugNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new DebugNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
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
		let Handle = self.store.insert_with_trigger("debug", Type, "");

		dev_log!(
			"extensions",

			"[DebugNamespace] registered debug provider handle={} type={}",

			Handle,

			Type
		);

		if let Some(Transport) = &self.transport {
			let Notification = serde_json::json!({
				"method": "debug.registerDebugConfigurationProvider",
				"parameters": {
					"extension_id": "grove-extension",
					"handle": Handle,
					"type": Type,
				}
			});

			if let Ok(Bytes) = serde_json::to_vec(&Notification) {
				let TransportClone = Arc::clone(Transport);

				if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
					Runtime.spawn(async move {
						let _ = TransportClone.SendNoResponse(&Bytes).await;
					});
				}
			}
		}

		let Store = Arc::clone(&self.store);

		let TransportForDispose = self.transport.as_ref().map(Arc::clone);

		Disposable::WithCallback(Box::new(move || {
			Store.remove(Handle);

			dev_log!(
				"extensions",

				"[DebugNamespace] disposed debug provider handle={}",

				Handle
			);

			if let Some(Transport) = &TransportForDispose {
				let Notification = serde_json::json!({
					"method": "debug.unregisterDebugConfigurationProvider",
					"parameters": {
						"extension_id": "grove-extension",
						"handle": Handle,
					}
				});

				if let Ok(Bytes) = serde_json::to_vec(&Notification) {
					let TransportClone = Arc::clone(Transport);

					if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
						Runtime.spawn(async move {
							let _ = TransportClone.SendNoResponse(&Bytes).await;
						});
					}
				}
			}
		}))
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

		let Notification = serde_json::json!({
			"method": Method,
			"parameters": {
				Key: Value,
				"extension_id": "grove-extension",
			}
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

		let Disposable = Namespace.RegisterDebugConfigurationProvider("node");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Disposable.dispose();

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
