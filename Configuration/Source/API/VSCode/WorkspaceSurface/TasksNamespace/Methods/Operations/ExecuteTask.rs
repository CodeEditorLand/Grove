//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Operations::ExecuteTask: Ask Mountain to execute `Task`; refuses when no transport is wired
//!
//! ## Contract
//!
//! - Ask Mountain to execute `Task`; refuses when no transport is wired.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceTasksNamespace {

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
			"id": format!("task-execution-{}", Hosted::Identity::UUID::Mint()),
			"startedAt": Hosted::Time::Now_Millis::Fn(),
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

		let Bytes = G!((serde_json::to_vec(&Notification)) |> Context("tasks.executeTask serialise"))?;

		let TransportClone = Arc::clone(Transport);

		let _ = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,

			async move {
				let _ = TransportClone.SendNoResponse(&Bytes).await;
			},
		);

		if let Ok(mut Executions) = self.executions.write() {
			Executions.push(Execution);
		}

		Ok(())
	}
}

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
		WorkspaceSurface::TasksNamespace::WorkspaceSurfaceTasksNamespace,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
