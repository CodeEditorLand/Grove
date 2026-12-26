//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::HexEncode: Encode bytes as lowercase hexadecimal
//!
//! ## Contract
//!
//! - Encode bytes as lowercase hexadecimal.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Encode bytes as lowercase hexadecimal.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(
	content:&[u8],
) -> String {

	let mut Out = String::with_capacity(content.len() * 2);

	for Byte in content {
		let _ = write!(&mut Out, "{:02x}", *Byte);
	}

	use std::fmt::Write as _;

	Out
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
