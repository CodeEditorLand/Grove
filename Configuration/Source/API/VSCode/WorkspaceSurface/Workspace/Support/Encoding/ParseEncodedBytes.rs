//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::ParseEncodedBytes: Parse a `workspace:encode` reply into bytes
//!
//! ## Contract
//!
//! - Parse a `workspace:encode` reply into bytes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Parse a `workspace:encode` reply into bytes.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(
	Value:&serde_json::Value,
) -> Option<Vec<u8>> {

	match Value {
		serde_json::Value::Array(Items) => {
			let Eliminated:Option<Vec<u8>> = Items
				.iter()
				.map(|Item| {
					Item.as_u64().and_then(|Byte| u8::try_from(Byte).ok())
				})
				.collect();

			Eliminated
		},

		serde_json::Value::String(Text) => {
			base64::engine::general_purpose::STANDARD.decode(Text).ok()
		},

		serde_json::Value::Object(Object) => {
			if let Some(serde_json::Value::String(Text)) = Object.get("base64")

			{
				base64::engine::general_purpose::STANDARD.decode(Text).ok()
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("contentBase64")

			{
				base64::engine::general_purpose::STANDARD.decode(Text).ok()
			} else if let Some(Inner) = Object.get("bytes") {
				Fn(Inner)
			} else if let Some(Inner) = Object.get("buffer") {
				Fn(Inner)
			} else if let Some(serde_json::Value::Array(Items)) =
				Object.get("content")

			{
				Fn(&serde_json::Value::Array(Items.clone()))
			} else {
				None
			}
		},

		_ => None,
	}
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
