//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::UTF16Bytes: UTF-16 encode `content` in little- or big-endian order without a BOM
//!
//! ## Contract
//!
//! - UTF-16 encode `content` in little- or big-endian order without a BOM.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// UTF-16 encode `content` in little- or big-endian order without a BOM.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(
	content:&str,

	BigEndian:bool,
) -> Vec<u8> {

	let mut Out = Vec::with_capacity(content.len() * 2);

	for Unit in content.encode_utf16() {
		Out.extend_from_slice(
			&(if BigEndian { Unit.to_be_bytes() } else { Unit.to_le_bytes() }),
		);
	}

	Out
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
			WorkspaceConfiguration::WorkspaceSurfaceWorkspaceConfiguration as WorkspaceConfiguration,
			WorkspaceFS::WorkspaceSurfaceWorkspaceFS as WorkspaceFS,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
