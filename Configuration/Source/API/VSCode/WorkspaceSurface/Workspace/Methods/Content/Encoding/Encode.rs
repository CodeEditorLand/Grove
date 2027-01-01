//! # VSCode::WorkspaceSurface::Workspace::Methods::Content::Encoding::Encode: Encode `content` to bytes
//!
//! ## Contract
//!
//! - Encode `content` to bytes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl WorkspaceSurfaceWorkspace {

	/// Encode `content` to bytes.
	///
	/// Uses the host's `workspace:encode` round-trip when wired; without a
	/// transport or a usable reply it falls back to the local codec selected
	/// by the options' `encoding` (default UTF-8).
	pub async fn Encode(
		&self,

		content:&str,

		options:Option<serde_json::Value>,
	) -> Result<Vec<u8>, String> {
		let Options = options.clone();

		match self
			.Request(
				"workspace:encode",

				serde_json::json!({ "content": content, "options": options }),
			)
			.await
		{
			Ok(Some(Value)) => {
				match ParseEncodedBytes(&Value) {
					Some(Bytes) => Ok(Bytes),

					None => {
						dev_log!(
							"workspace",

							"[Encode] unrecognized reply shape; using UTF-8 \
							 fallback"
						);

						EncodeLocally(content, &Options)
					},
				}
			},

			Ok(None) => EncodeLocally(content, &Options),

			Err(e) => {
				dev_log!(
					"workspace",

					"[Encode] host encode unavailable ({}); using local \
					 codec",
					e
				);

				EncodeLocally(content, &Options)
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
				Support::Encoding::{
					EncodeLocally::Fn as EncodeLocally,
					ParseEncodedBytes::Fn as ParseEncodedBytes,
				},
			},
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
