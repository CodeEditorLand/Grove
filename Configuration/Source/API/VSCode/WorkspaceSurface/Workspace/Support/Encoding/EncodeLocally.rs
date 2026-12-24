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

		"utf16le" | "utf-16le" => Ok(Utf16Bytes(content, false)),

		"utf16be" | "utf-16be" => Ok(Utf16Bytes(content, true)),

		"base64" => {
			base64::engine::general_purpose::STANDARD
				.decode(content.trim())
				.map_err(|e| format!("workspace.encode: invalid base64: {}", e))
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

use crate::API::VSCode::WorkspaceSurface::Workspace::Support::Encoding::{
	Encoding_Name::Fn as Encoding_Name,
	HexDecode::Fn as HexDecode,
	Utf16Bytes::Fn as Utf16Bytes,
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
