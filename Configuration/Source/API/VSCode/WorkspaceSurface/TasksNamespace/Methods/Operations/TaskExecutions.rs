//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Operations::TaskExecutions: List the active task executions
//!
//! ## Contract
//!
//! - List the active task executions.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceTasksNamespace {

	/// List the active task executions.
	pub async fn TaskExecutions(
		&self,
	) -> Result<Vec<serde_json::Value>, String> {
		match self.Request("tasks:taskExecutions", serde_json::json!({})).await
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
