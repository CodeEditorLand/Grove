//! # VSCode::WorkspaceSurface::Workspace::Methods::Path::StripURI: Strip a `file://` URI scheme and trailing slash
//!
//! ## Contract
//!
//! - Strip a `file://` URI scheme and trailing slash.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Strip a `file://` URI scheme and trailing slash.
	pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn StripURI(uri:&str) -> String {
		let mut Path = uri.strip_prefix("file://").unwrap_or(uri).to_string();

		#[cfg(windows)]
		if Path.starts_with('/') {
			let Bytes = Path.as_bytes();

			if Bytes.len() >= 3
				&& Bytes[1].is_ascii_alphabetic()
				&& Bytes[2] == b':'
			{
				Path.remove(0);
			}
		}

		Path.trim_end_matches('/').to_string()
	}
}

use crate::API::VSCode::WorkspaceSurface::Workspace::Struct;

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
