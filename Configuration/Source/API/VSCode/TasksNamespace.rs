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
//! - `FetchTasks(<Filter>) -> Result<Vec<serde_json::Value>, String>` and
//!   `TaskExecutions() -> Result<Vec<serde_json::Value>, String>`: round-trip
//!   `tasks:fetchTasks` / `tasks:taskExecutions`. `TaskExecutions` falls back
//!   to the local execution registry when the host has no handler or no
//!   transport is wired; `ExecuteTask` records each accepted execution there
//!   before forwarding.
//! - `OnDidStartTask`, `OnDidEndTask`, `OnDidStartTaskProcess` and
//!   `OnDidEndTaskProcess`: register event subscriptions and forward their
//!   lifecycle notifications.
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the provider object to Mountain, only the task type string.
//! - Serialization failures for forwarded notifications are discarded.
//! - Local executions are in-memory only; they are not reconciled with host
//!   `tasks:taskExecutions` replies and do not transition to a finished state
//!   without a host event.

use std::sync::Arc;
use std::sync::RwLock;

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

	/// Locally tracked task executions started through this namespace.
	executions:Arc<RwLock<Vec<serde_json::Value>>>,
}

impl Clone for TasksNamespace {
	fn clone(&self) -> Self {
		Self {
			executions:Arc::clone(&self.executions),

			store:Arc::clone(&self.store),

			transport:self.transport.clone(),
		}
	}
}

impl TasksNamespace {
	/// Create a new TasksNamespace instance (local storage only).
	pub fn new() -> Self {
		Self {
			executions:Arc::new(RwLock::new(Vec::new())),

			store:Arc::new(ProviderStore::default()),

			transport:None,
		}
	}

	/// Create a new TasksNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			executions:Arc::new(RwLock::new(Vec::new())),

			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active task provider registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Register a task provider for `Type`; returns a `Disposable` that
	/// removes the registration and forwards the unregistration.
	pub fn RegisterTaskProvider(&self, Type:&str) -> Disposable {
		super::Registration::Register_Type(
			&self.store,
			&self.transport,
			"task",
			Type,
			"tasks.registerTaskProvider",
			"tasks.unregisterTaskProvider",
			"TasksNamespace",
			"registered task provider",
			"disposed task provider",
		)
	}

	/// Send one `tasks:*` request and parse its JSON reply.
	async fn Request(
		&self,

		Method:&str,

		Parameters:serde_json::Value,
	) -> Result<serde_json::Value, String> {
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

		serde_json::from_slice(&Response)
			.map_err(|e| format!("{} parse: {}", Method, e))
	}

	/// Fetch the tasks known to Mountain.
	pub async fn FetchTasks(
		&self,

		Filter:Option<serde_json::Value>,
	) -> Result<Vec<serde_json::Value>, String> {
		match self
			.Request(
				"tasks:fetchTasks",
				serde_json::json!({ "filter": Filter }),
			)
			.await?
		{
			serde_json::Value::Array(Items) => Ok(Items),

			serde_json::Value::Object(Object) => {
				Ok(Object
					.get("tasks")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			serde_json::Value::Null => Ok(Vec::new()),

			Other => Err(format!(
				"tasks:fetchTasks: unexpected reply shape {}",
				Other
			)),
		}
	}

	/// List the active task executions.
	pub async fn TaskExecutions(
		&self,
	) -> Result<Vec<serde_json::Value>, String> {
		match self
			.Request("tasks:taskExecutions", serde_json::json!({}))
			.await
		{
			Ok(serde_json::Value::Array(Items)) => Ok(Items),

			Ok(serde_json::Value::Object(Object)) => {
				Ok(Object
					.get("executions")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			_ => Ok(self.LocalTaskExecutions()),
		}
	}

	/// Snapshot the locally tracked task executions.
	pub fn LocalTaskExecutions(&self) -> Vec<serde_json::Value> {
		self.executions
			.read()
			.map(|Executions| Executions.clone())
			.unwrap_or_default()
	}

	/// Register one `tasks.<event>` subscription.
	fn Subscribe(&self, Event:&str) -> Disposable {
		let Method = format!("tasks.{}", Event);

		super::Registration::Register(
			&self.store,
			&self.transport,
			"taskEvent",
			Event,
			"",
			&Method,
			"tasks.unregisterEvent",
			"TasksNamespace",
			"subscribed to task event",
			"unsubscribed from task event",
		)
	}

	/// Subscribe to task starts.
	pub fn OnDidStartTask(&self) -> Disposable {
		self.Subscribe("onDidStartTask")
	}

	/// Subscribe to task ends.
	pub fn OnDidEndTask(&self) -> Disposable { self.Subscribe("onDidEndTask") }

	/// Subscribe to task-process starts.
	pub fn OnDidStartTaskProcess(&self) -> Disposable {
		self.Subscribe("onDidStartTaskProcess")
	}

	/// Subscribe to task-process ends.
	pub fn OnDidEndTaskProcess(&self) -> Disposable {
		self.Subscribe("onDidEndTaskProcess")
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

		let Execution = serde_json::json!({
			"id": format!("task-execution-{}", uuid::Uuid::new_v4()),
			"startedAt": std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|Duration| Duration.as_millis() as u64)
				.unwrap_or(0),
			"state": "running",
			"task": Task.clone(),
		});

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

		if let Ok(mut Executions) = self.executions.write() {
			Executions.push(Execution);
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

		let Handle = Namespace.RegisterTaskProvider("npm");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Handle.dispose();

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
