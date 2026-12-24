//! # API::VSCode::WorkspaceSurface::TasksNamespace::Methods::Operations::FetchTasks: Fetch the tasks known to Mountain
//!
//! ## Contract
//!
//! - Fetch the tasks known to Mountain.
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

			Other => {
				Err(format!(
					"tasks:fetchTasks: unexpected reply shape {}",
					Other
				))
			},
		}
	}
}
