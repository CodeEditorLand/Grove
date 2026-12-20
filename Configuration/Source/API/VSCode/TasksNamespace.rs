//! # VSCode::TasksNamespace: the `tasks` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `RegisterTaskProvider(<Type>) -> Disposable`: stores a registration under
//!   `"task"` with `<Type>` as selector, forwards a
//!   `tasks.registerTaskProvider` notification (`{extension_id, handle, type}`)
//!   when a transport is wired, and returns a `Disposable` that removes the
//!   registration and forwards `tasks.unregisterTaskProvider` (`{extension_id,
//!   handle}`).
//! - `ExecuteTask(<Task>) -> Result<(), String>`: forwards `tasks.executeTask`
//!   (`{task}`) through the transport; refuses with `Err` when no transport is
//!   wired (mechanism: `Result`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the provider object to Mountain, only the task type string.
//! - Serialization failures for forwarded notifications are discarded.
//! - `ExecuteTask` does not track executions; it only forwards the request.

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport, dev_log};

use super::{Disposable::Disposable, ProviderStore::ProviderStore};

/// Tasks namespace - the `vscode.tasks` surface.
#[derive(Debug)]
pub struct TasksNamespace {

	/// Active task provider registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,
}

impl Clone for TasksNamespace {

	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl TasksNamespace {

	/// Create a new TasksNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new TasksNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active task provider registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Register a task provider for `Type`; returns a `Disposable` that
	/// removes the registration and forwards the unregistration.
	pub fn RegisterTaskProvider(&self, Type:&str) -> Disposable {
		let Handle = self.store.insert_with_trigger("task", Type, "");

		dev_log!(
			"extensions",

			"[TasksNamespace] registered task provider handle={} type={}",

			Handle,

			Type
		);

		if let Some(Transport) = &self.transport {
			let Notification = serde_json::json!({
				"method": "tasks.registerTaskProvider",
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

				"[TasksNamespace] disposed task provider handle={}",

				Handle
			);

			if let Some(Transport) = &TransportForDispose {
				let Notification = serde_json::json!({
					"method": "tasks.unregisterTaskProvider",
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

	/// Ask Mountain to execute `Task`; refuses when no transport is wired.
	///
	/// # Errors
	///
	/// Returns `Err` when no transport is wired or the request cannot be
	/// serialised.
	pub fn ExecuteTask(&self, Task:serde_json::Value) -> Result<(), String> {
		let Some(Transport) = &self.transport else {
			return Err("tasks.executeTask requires a transport".to_string());
		};

		let Notification = serde_json::json!({
			"method": "tasks.executeTask",
			"parameters": {
				"extension_id": "grove-extension",
				"task": Task,
			}
		});

		let Bytes = serde_json::to_vec(&Notification)
			.map_err(|e| format!("tasks.executeTask serialise: {}", e))?;

		let TransportClone = Arc::clone(Transport);

		if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
			Runtime.spawn(async move {
				let _ = TransportClone.SendNoResponse(&Bytes).await;
			});
		}

		Ok(())
	}
}

impl Default for TasksNamespace {

	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RegisterTaskProviderStoresAndDisposes() {
		let Namespace = TasksNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Disposable = Namespace.RegisterTaskProvider("npm");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Disposable.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}

	#[test]
	fn ExecuteTaskWithoutTransportRefuses() {
		let Namespace = TasksNamespace::new();

		let Refused =
			Namespace.ExecuteTask(serde_json::json!({ "type": "npm" }));

		assert!(Refused.is_err());

		assert!(Refused.unwrap_err().contains("transport"));
	}
}
