//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::Encoding_Name: Extract the requested encoding name, defaulting to `utf8`
//!
//! ## Contract
//!
//! - Extract the requested encoding name, defaulting to `utf8`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract the requested encoding name, defaulting to `utf8`.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(
	options:&Option<serde_json::Value>,
) -> String {

	let Raw = match options {
		Some(serde_json::Value::String(Text)) => Some(Text.as_str()),

		Some(serde_json::Value::Object(Object)) => {
			Object
				.get("encoding")
				.or_else(|| Object.get("Encoding"))
				.and_then(serde_json::Value::as_str)
		},

		_ => None,
	};

	Raw.unwrap_or("utf8").trim().to_ascii_lowercase()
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
