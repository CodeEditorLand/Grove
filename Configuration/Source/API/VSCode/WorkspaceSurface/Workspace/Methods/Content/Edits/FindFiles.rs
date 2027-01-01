//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Edits::FindFiles: Find files matching `Include` and excluding `Exclude`
//!
//! ## Contract
//!
//! - Find files matching `Include` and excluding `Exclude`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Find files matching `Include` and excluding `Exclude`.
	pub async fn FindFiles(
		&self,

		include:Option<String>,

		exclude:Option<String>,
	) -> Result<Vec<String>, String> {
		let reply = match self
			.Request(
				"workspace:findFiles",

				serde_json::json!({ "exclude": exclude, "include": include }),
			)
			.await
		{
			Ok(reply) => reply,

			Err(e) => {
				dev_log!("workspace", "[FindFiles] error: {}", e);

				return Ok(Vec::new());
			},
		};

		let Some(Value) = reply else {
			return Ok(Vec::new());
		};

		match Value {
			serde_json::Value::Array(Items) => {
				Ok(Items
					.into_iter()
					.filter_map(|Item| {
						match Item {
							serde_json::Value::String(Path) => Some(Path),

							serde_json::Value::Object(Object) => {
								Object
									.get("fsPath")
									.or_else(|| Object.get("path"))
									.or_else(|| Object.get("uri"))
									.and_then(serde_json::Value::as_str)
									.map(String::from)
							},

							_ => None,
						}
					})
					.collect())
			},

			serde_json::Value::Object(Object) => {
				Ok(Object
					.get("files")
					.or_else(|| Object.get("paths"))
					.and_then(serde_json::Value::as_array)
					.map(|Items| {
						Items
							.iter()
							.filter_map(|Item| Item.as_str().map(String::from))
							.collect()
					})
					.unwrap_or_default())
			},

			_ => Ok(Vec::new()),
		}
	}
}

use std::sync::{Arc, RwLock};

use base64::Engine;

use serde::{Deserialize, Serialize};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WorkspaceSurface::{
			Workspace::WorkspaceSurfaceWorkspace,
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
