//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Operations::ExecuteTask: Ask Mountain to execute `Task`; refuses when no transport is wired
//!
//! ## Contract
//!
//! - Ask Mountain to execute `Task`; refuses when no transport is wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WorkspaceSurface::TasksNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};

impl Struct {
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
