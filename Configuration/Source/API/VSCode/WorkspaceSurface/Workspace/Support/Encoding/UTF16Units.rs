//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::UTF16Units: UTF-16 decode `content`; a trailing odd byte is ignored
//!
//! ## Contract
//!
//! - UTF-16 decode `content`; a trailing odd byte is ignored.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// UTF-16 decode `content`; a trailing odd byte is ignored.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(
	content:&[u8],

	BigEndian:bool,
) -> Vec<u16> {

	content
		.chunks_exact(2)
		.map(|Chunk| {
			if BigEndian {
				u16::from_be_bytes([Chunk[0], Chunk[1]])
			} else {
				u16::from_le_bytes([Chunk[0], Chunk[1]])
			}
		})
		.collect()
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
