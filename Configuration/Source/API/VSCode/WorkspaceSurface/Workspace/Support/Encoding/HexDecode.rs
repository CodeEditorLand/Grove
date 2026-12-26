//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::HexDecode: Decode a hexadecimal string into bytes
//!
//! ## Contract
//!
//! - Decode a hexadecimal string into bytes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Decode a hexadecimal string into bytes.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(
	content:&str,
) -> Result<Vec<u8>, String> {

	let Digits:Vec<char> = content
		.chars()
		.filter(|Character| !Character.is_whitespace())
		.collect();

	if Digits.len() % 2 != 0 {
		return Err(
			"workspace.encode: hex content has an odd number of digits"
				.to_string(),
		);
	}

	let mut Out = Vec::with_capacity(Digits.len() / 2);

	for Pair in Digits.chunks_exact(2) {
		Out.push(
			((Pair[0].to_digit(16).ok_or_else(|| {
				format!("workspace.encode: invalid hex digit '{}'", Pair[0])
			})? << 4)
				| Pair[1].to_digit(16).ok_or_else(|| {
					format!("workspace.encode: invalid hex digit '{}'", Pair[1])
				})?) as u8,
		);
	}

	Ok(Out)
}

use std::sync::{Arc, RwLock};

use base64::Engine;

use serde::{Deserialize, Serialize};

use serde_json;

use crate::{
	API::VSCode::{
		Contract::{
			Disposable::Struct as Disposable,
			ProviderStore::Struct as ProviderStore,
			Registration,
		},
		WorkspaceSurface::{
			WorkspaceConfiguration::Struct as WorkspaceConfiguration,
			WorkspaceFS::Struct as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
