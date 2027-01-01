//! # VSCode::WorkspaceSurface::WorkspaceFS::Methods::Operations::ReadFile: Read the entire contents of the file at `uri`
//!
//! ## Contract
//!
//! - Read the entire contents of the file at `uri`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceFS {

	/// Read the entire contents of the file at `uri`.
	pub async fn ReadFile(&self, uri:&str) -> Result<Vec<u8>, String> {
		let Some(Value) = self
			.Request(
				"file:read",

				serde_json::json!([Self::Path_Argument(
					uri,

					"workspace:fsReadFile"
				)?]),
			)
			.await?
		else {
			return Err("file:read: host returned no reply".to_string());
		};

		ParseBytes(&Value, "file:read")
	}
}

use std::sync::Arc;

use base64::Engine;

use serde::{Deserialize, Serialize};

use serde_json;

use crate::{
	API::VSCode::WorkspaceSurface::WorkspaceFS::{
		WorkspaceSurfaceWorkspaceFS,
		Support::ParseBytes::Fn as ParseBytes,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
