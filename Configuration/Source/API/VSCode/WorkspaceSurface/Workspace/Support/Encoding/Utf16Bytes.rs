//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::Utf16Bytes: UTF-16 encode `content` in little- or big-endian order without a BOM
//!
//! ## Contract
//!
//! - UTF-16 encode `content` in little- or big-endian order without a BOM.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// UTF-16 encode `content` in little- or big-endian order without a BOM.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(content:&str, BigEndian:bool) -> Vec<u8> {
	let mut Out = Vec::with_capacity(content.len() * 2);

	for Unit in content.encode_utf16() {
		let Bytes =
			if BigEndian { Unit.to_be_bytes() } else { Unit.to_le_bytes() };

		Out.extend_from_slice(&Bytes);
	}

	Out
}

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
