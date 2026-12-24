//! # VSCode::WorkspaceSurface::WorkspaceFs::Methods::Operations::ReadFile: Read the entire contents of the file at `uri`
//!
//! ## Contract
//!
//! - Read the entire contents of the file at `uri`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WorkspaceSurface::WorkspaceFs::Struct;

use crate::API::VSCode::WorkspaceSurface::WorkspaceFs::Support::ParseBytes::Fn as ParseBytes;

use std::sync::Arc;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Read the entire contents of the file at `uri`.
	pub async fn ReadFile(&self, uri:&str) -> Result<Vec<u8>, String> {
		let Argument = Self::Path_Argument(uri, "workspace:fsReadFile")?;

		let Reply =
			self.Request("file:read", serde_json::json!([Argument])).await?;

		let Some(Value) = Reply else {
			return Err("file:read: host returned no reply".to_string());
		};

		ParseBytes(&Value, "file:read")
	}
}
