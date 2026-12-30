//! # VSCode::WorkspaceSurface::WorkspaceFS::Methods::Operations::CreateDirectory: Create the directory at `uri` (and any missing parents)
//!
//! ## Contract
//!
//! - Create the directory at `uri` (and any missing parents).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Create the directory at `uri` (and any missing parents).
	pub async fn CreateDirectory(&self, uri:&str) -> Result<(), String> {
		self.Request(
			"file:mkdir",

			serde_json::json!([Self::Path_Argument(
				uri,

				"workspace:fsCreateDirectory"
			)?]),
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
	API::VSCode::WorkspaceSurface::WorkspaceFS::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
