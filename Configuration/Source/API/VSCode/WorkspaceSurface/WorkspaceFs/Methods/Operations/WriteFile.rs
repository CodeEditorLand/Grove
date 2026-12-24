//! # VSCode::WorkspaceSurface::WorkspaceFs::Methods::Operations::WriteFile: Write `content` to the file at `uri`, replacing its contents
//!
//! ## Contract
//!
//! - Write `content` to the file at `uri`, replacing its contents.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Write `content` to the file at `uri`, replacing its contents.
	pub async fn WriteFile(
		&self,

		uri:&str,

		content:&[u8],
	) -> Result<(), String> {
		let Argument = Self::Path_Argument(uri, "workspace:fsWriteFile")?;

		let Encoded = base64::engine::general_purpose::STANDARD.encode(content);

		self.Request(
			"file:write",
			serde_json::json!([Argument, { "buffer": Encoded }]),
		)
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
