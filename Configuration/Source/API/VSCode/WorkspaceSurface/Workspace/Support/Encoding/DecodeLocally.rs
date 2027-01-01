//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::DecodeLocally: Decode bytes with the requested local codec
//!
//! ## Contract
//!
//! - Decode bytes with the requested local codec.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Decode bytes with the requested local codec.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(
	content:&[u8],

	options:&Option<serde_json::Value>,
) -> Result<String, String> {

	match Encoding_Name(options).as_str() {
		"utf8" | "utf-8" => Ok(String::from_utf8_lossy(content).to_string()),

		"utf16le" | "utf-16le" => {
			Ok(String::from_utf16_lossy(&UTF16Units(content, false)))
		},

		"utf16be" | "utf-16be" => {
			Ok(String::from_utf16_lossy(&UTF16Units(content, true)))
		},

		"base64" => {
			Ok(base64::engine::general_purpose::STANDARD.encode(content))
		},

		"hex" => Ok(HexEncode(content)),

		"ascii" | "latin1" | "binary" => {
			Ok(content.iter().map(|Byte| *Byte as char).collect())
		},

		Other => {
			Err(format!("workspace.decode: unsupported encoding '{}'", Other))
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
				HexEncode::Fn as HexEncode,
				UTF16Units::Fn as UTF16Units,
			},
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
