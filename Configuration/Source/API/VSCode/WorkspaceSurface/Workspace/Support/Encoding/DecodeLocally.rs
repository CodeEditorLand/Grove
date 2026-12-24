//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::DecodeLocally: Decode bytes with the requested local codec
//!
//! ## Contract
//!
//! - Decode bytes with the requested local codec.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use std::sync::{Arc, RwLock};

use crate::API::VSCode::WorkspaceSurface::Workspace::Support::Encoding::{
	Encoding_Name::Fn as Encoding_Name,
	HexEncode::Fn as HexEncode,
	Utf16Units::Fn as Utf16Units,
};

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

/// Decode bytes with the requested local codec.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(
	content:&[u8],

	options:&Option<serde_json::Value>,
) -> Result<String, String> {
	match Encoding_Name(options).as_str() {
		"utf8" | "utf-8" => Ok(String::from_utf8_lossy(content).to_string()),

		"utf16le" | "utf-16le" => {
			Ok(String::from_utf16_lossy(&Utf16Units(content, false)))
		},

		"utf16be" | "utf-16be" => {
			Ok(String::from_utf16_lossy(&Utf16Units(content, true)))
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
