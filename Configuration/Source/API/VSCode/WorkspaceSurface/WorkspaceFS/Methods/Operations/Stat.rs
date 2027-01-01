//! # VSCode::WorkspaceSurface::WorkspaceFS::Methods::Operations::Stat: Retrieve metadata about the file at `uri`
//!
//! ## Contract
//!
//! - Retrieve metadata about the file at `uri`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceFS {

	/// Retrieve metadata about the file at `uri`.
	pub async fn Stat(&self, uri:&str) -> Result<Option<FileStat>, String> {
		let Some(Value) = self
			.Request(
				"file:stat",

				serde_json::json!([Self::Path_Argument(
					uri,

					"workspace:fsStat"
				)?]),
			)
			.await?
		else {
			return Ok(None);
		};

		Ok(Some(ParseFileStat(&Value)))
	}
}

use std::sync::Arc;

use base64::Engine;

use serde::{Deserialize, Serialize};

use serde_json;

use crate::{
	API::VSCode::WorkspaceSurface::WorkspaceFS::{
		FileStat::WorkspaceFSFileStat as FileStat,
		WorkspaceSurfaceWorkspaceFS,
		Support::ParseFileStat::Fn as ParseFileStat,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
