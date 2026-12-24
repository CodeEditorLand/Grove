//! # VSCode::WorkspaceSurface::WorkspaceFs::Methods::Operations::Rename: Rename `source` to `target`
//!
//! ## Contract
//!
//! - Rename `source` to `target`.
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
	/// Rename `source` to `target`.
	pub async fn Rename(
		&self,

		source:&str,

		target:&str,

		options:Option<serde_json::Value>,
	) -> Result<(), String> {
		let _ = options;

		let Source_Argument =
			Self::Path_Argument(source, "workspace:fsRename")?;

		let Target_Argument =
			Self::Path_Argument(target, "workspace:fsRename")?;

		self.Request(
			"file:rename",
			serde_json::json!([Source_Argument, Target_Argument]),
		)
		.await?;

		Ok(())
	}
}
