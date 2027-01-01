//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::EncodeLocally: Encode text with the requested local codec
//!
//! ## Contract
//!
//! - Encode text with the requested local codec.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Encode text with the requested local codec.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(
	content:&str,

	options:&Option<serde_json::Value>,
) -> Result<Vec<u8>, String> {

	match Encoding_Name(options).as_str() {
		"utf8" | "utf-8" => Ok(content.as_bytes().to_vec()),

		"utf16le" | "utf-16le" => Ok(UTF16Bytes(content, false)),

		"utf16be" | "utf-16be" => Ok(UTF16Bytes(content, true)),

		"base64" => {
			G!((base64::engine::general_purpose::STANDARD
				.decode(content.trim())) |> Context("workspace.encode: invalid base64"))
		},

		"hex" => HexDecode(content),

		"ascii" | "latin1" | "binary" => {
			Ok(content.chars().map(|Character| Character as u8).collect())
		},

		Other => {
			Err(format!("workspace.encode: unsupported encoding '{}'", Other))
		},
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
			Workspace::Support::Encoding::{
				Encoding_Name::Fn as Encoding_Name,
				HexDecode::Fn as HexDecode,
				UTF16Bytes::Fn as UTF16Bytes,
			},
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
