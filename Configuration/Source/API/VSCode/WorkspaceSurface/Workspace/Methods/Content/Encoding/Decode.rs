//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Encoding::Decode: Decode `content` to a string
//!
//! ## Contract
//!
//! - Decode `content` to a string.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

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

use std::sync::{Arc, RwLock};

use base64::Engine;

use serde::{Deserialize, Serialize};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
			Registration,
		},
		WorkspaceSurface::{
			Workspace::{
				WorkspaceSurfaceWorkspace,
				Support::Encoding::DecodeLocally::Fn as DecodeLocally,
			},
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
