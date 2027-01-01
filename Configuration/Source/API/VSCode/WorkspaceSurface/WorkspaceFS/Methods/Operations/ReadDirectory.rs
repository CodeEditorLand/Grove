//! # VSCode::WorkspaceSurface::WorkspaceFS::Methods::Operations::ReadDirectory: List the entries of the directory at `uri`
//!
//! ## Contract
//!
//! - List the entries of the directory at `uri`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceFS {

	/// List the entries of the directory at `uri`.
	pub async fn ReadDirectory(
		&self,

		uri:&str,
	) -> Result<Vec<(String, u32)>, String> {
		let Some(Value) = self
			.Request(
				"file:readdir",

				serde_json::json!([Self::Path_Argument(
					uri,

					"workspace:fsReadDirectory"
				)?]),
			)
			.await?
		else {
			return Err("file:readdir: host returned no reply".to_string());
		};

		let Items = match Value {
			serde_json::Value::Array(Items) => Items,

			serde_json::Value::Object(Object) => {
				Object
					.get("entries")
					.or_else(|| Object.get("items"))
					.and_then(serde_json::Value::as_array)
					.cloned()
					.ok_or_else(|| {
						"file:readdir: reply object has no entries/items array"
							.to_string()
					})?
			},

			_ => return Err(
				"file:readdir: reply is not an array or { entries | items }"
					.to_string(),
			),
		};

		let mut Entries = Vec::with_capacity(Items.len());

		for Item in Items {
			match Item {
				serde_json::Value::Array(Parts) => {
					let FileType = Parts
						.get(1)
						.and_then(serde_json::Value::as_u64)
						.unwrap_or(0) as u32;

					Entries.push((
						Parts
							.first()
							.and_then(serde_json::Value::as_str)
							.map(String::from)
							.ok_or_else(|| {
								"file:readdir: entry array has no string name"
									.to_string()
							})?,

						FileType,
					));
				},

				serde_json::Value::Object(Object) => {
					let FileType = Object
						.get("type")
						.or_else(|| Object.get("fileType"))
						.and_then(serde_json::Value::as_u64)
						.unwrap_or(0) as u32;

					Entries.push((
						Object
							.get("name")
							.and_then(serde_json::Value::as_str)
							.map(String::from)
							.ok_or_else(|| {
								"file:readdir: entry object has no string name"
									.to_string()
							})?,

						FileType,
					));
				},

				_ => {
					return Err(
						"file:readdir: entry is not an array or object"
							.to_string(),
					);
				},
			}
		}

		Ok(Entries)
	}
}

use std::sync::Arc;

use base64::Engine;

use serde::{Deserialize, Serialize};

use serde_json;

use crate::{
	API::VSCode::WorkspaceSurface::WorkspaceFS::WorkspaceSurfaceWorkspaceFS,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
