//! # VSCode::WorkspaceSurface::WorkspaceFs::Methods::Operations::Stat: Retrieve metadata about the file at `uri`
//!
//! ## Contract
//!
//! - Retrieve metadata about the file at `uri`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Retrieve metadata about the file at `uri`.
	pub async fn Stat(&self, uri:&str) -> Result<Option<FileStat>, String> {
		let Argument = Self::Path_Argument(uri, "workspace:fsStat")?;

		let Reply =
			self.Request("file:stat", serde_json::json!([Argument])).await?;

		let Some(Value) = Reply else {
			return Ok(None);
		};

		Ok(Some(ParseFileStat(&Value)))
	}
}

use crate::API::VSCode::WorkspaceSurface::WorkspaceFs::Struct;

use crate::API::VSCode::WorkspaceSurface::WorkspaceFs::FileStat::Struct as FileStat;
use crate::API::VSCode::WorkspaceSurface::WorkspaceFs::Support::ParseFileStat::Fn as ParseFileStat;

use std::sync::Arc;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
