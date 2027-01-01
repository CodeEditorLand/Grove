//! # VSCode::WorkspaceSurface::WorkspaceFS::Methods::Operations::Rename: Rename `source` to `target`
//!
//! ## Contract
//!
//! - Rename `source` to `target`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceFS {

	/// Rename `source` to `target`.
	pub async fn Rename(
		&self,

		source:&str,

		target:&str,

		options:Option<serde_json::Value>,
	) -> Result<(), String> {
		let _ = options;

		self.Request(
			"file:rename",

			serde_json::json!([
				Self::Path_Argument(source, "workspace:fsRename")?,

				Self::Path_Argument(target, "workspace:fsRename")?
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
