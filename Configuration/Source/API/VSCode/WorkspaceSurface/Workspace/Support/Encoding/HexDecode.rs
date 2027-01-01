//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::HexDecode: Decode a hexadecimal string into bytes
//!
//! ## Contract
//!
//! - Decode a hexadecimal string into bytes.
//! - Delegates decoding to `Hosted::Hex::Decode`; Grove owns only the
//!   `workspace.encode:` error prefix expected by its callers.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Decode a hexadecimal string into bytes.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(
	content:&str,
) -> Result<Vec<u8>, String> {

	Hosted::Hex::Decode::Fn(content)
		.map_err(|Why| format!("workspace.encode: {Why}"))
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
