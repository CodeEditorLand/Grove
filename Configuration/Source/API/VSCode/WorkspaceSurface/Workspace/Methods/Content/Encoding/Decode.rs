//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Encoding::Decode: Decode `content` to a string
//!
//! ## Contract
//!
//! - Decode `content` to a string.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WorkspaceSurface::Workspace::Struct;

use crate::API::VSCode::WorkspaceSurface::Workspace::Support::Encoding::DecodeLocally::Fn as DecodeLocally;

use std::sync::{Arc, RwLock};

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::{
	Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore, Registration},
	WorkspaceSurface::{
		WorkspaceConfiguration::Struct as WorkspaceConfiguration,
		WorkspaceFs::Struct as WorkspaceFs,
	},
};

impl Struct {
	/// Decode `content` to a string.
	///
	/// Uses the host's `workspace:decode` round-trip when wired; without a
	/// transport or a usable reply it falls back to the local codec selected
	/// by the options' `encoding` (default lossy UTF-8).
	pub async fn Decode(
		&self,

		content:&[u8],

		options:Option<serde_json::Value>,
	) -> Result<String, String> {
		let Options = options.clone();

		let Encoded = base64::engine::general_purpose::STANDARD.encode(content);

		match self
			.Request(
				"workspace:decode",
				serde_json::json!({
					"contentBase64": Encoded,
					"contentLength": content.len(),
					"options": options,
				}),
			)
			.await
		{
			Ok(Some(serde_json::Value::String(Text))) => Ok(Text),

			Ok(Some(serde_json::Value::Object(Object))) => {
				Object
					.get("content")
					.or_else(|| Object.get("text"))
					.and_then(serde_json::Value::as_str)
					.map(String::from)
					.ok_or_else(|| {
						"workspace:decode reply object has no content"
							.to_string()
					})
			},

			Ok(_) => DecodeLocally(content, &Options),

			Err(e) => {
				dev_log!(
					"workspace",
					"[Decode] host decode unavailable ({}); using local \
					 codec",
					e
				);

				DecodeLocally(content, &Options)
			},
		}
	}
}
