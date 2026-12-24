//! # VSCode::WorkspaceSurface::WorkspaceFs::Methods::Operations::Delete: Delete the file or directory at `uri`
//!
//! ## Contract
//!
//! - Delete the file or directory at `uri`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Delete the file or directory at `uri`.
	pub async fn Delete(
		&self,

		uri:&str,

		options:Option<serde_json::Value>,
	) -> Result<(), String> {
		let Argument = Self::Path_Argument(uri, "workspace:fsDelete")?;

		let Options = options.unwrap_or_else(|| serde_json::json!({}));

		self.Request("file:delete", serde_json::json!([Argument, Options]))
			.await?;

		Ok(())
	}
}

use crate::API::VSCode::WorkspaceSurface::WorkspaceFs::Struct;

use std::sync::Arc;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
