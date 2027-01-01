//! # VSCode::WorkspaceSurface::WorkspaceFS::Methods::Operations::Delete: Delete the file or directory at `uri`
//!
//! ## Contract
//!
//! - Delete the file or directory at `uri`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceFS {

	/// Delete the file or directory at `uri`.
	pub async fn Delete(
		&self,

		uri:&str,

		options:Option<serde_json::Value>,
	) -> Result<(), String> {
		self.Request(
			"file:delete",

			serde_json::json!([
				Self::Path_Argument(uri, "workspace:fsDelete")?,

				options.unwrap_or_else(|| serde_json::json!({}))
			]),
		)
		.await?;

		Ok(())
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
