//! # VSCode::WorkspaceSurface::WorkspaceFS::Methods::Operations::Copy: Copy `source` to `target`
//!
//! ## Contract
//!
//! - Copy `source` to `target`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspaceFS {

	/// Copy `source` to `target`.
	pub async fn Copy(
		&self,

		source:&str,

		target:&str,

		options:Option<serde_json::Value>,
	) -> Result<(), String> {
		let _ = options;

		self.Request(
			"file:copy",

			serde_json::json!([
				Self::Path_Argument(source, "workspace:fsCopy")?,

				Self::Path_Argument(target, "workspace:fsCopy")?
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
