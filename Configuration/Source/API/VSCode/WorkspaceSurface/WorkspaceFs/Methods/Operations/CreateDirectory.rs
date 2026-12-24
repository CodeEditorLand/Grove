//! # VSCode::WorkspaceSurface::WorkspaceFs::Methods::Operations::CreateDirectory: Create the directory at `uri` (and any missing parents)
//!
//! ## Contract
//!
//! - Create the directory at `uri` (and any missing parents).
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WorkspaceSurface::WorkspaceFs::Struct;

use std::sync::Arc;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Create the directory at `uri` (and any missing parents).
	pub async fn CreateDirectory(&self, uri:&str) -> Result<(), String> {
		let Argument = Self::Path_Argument(uri, "workspace:fsCreateDirectory")?;

		self.Request("file:mkdir", serde_json::json!([Argument])).await?;

		Ok(())
	}
}
