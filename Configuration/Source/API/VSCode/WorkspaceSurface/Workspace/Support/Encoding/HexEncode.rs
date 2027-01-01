//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::HexEncode: Encode bytes as lowercase hexadecimal
//!
//! ## Contract
//!
//! - Encode bytes as lowercase hexadecimal.
//! - Delegates to `Hosted::Hex::Fn`, the one lowercase hex encoder; Grove owns
//!   only this workspace-encoding call site.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Encode bytes as lowercase hexadecimal.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(
	content:&[u8],
) -> String {

	Hosted::Hex::Fn(content)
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
