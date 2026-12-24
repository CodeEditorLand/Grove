//! # VSCode::WorkspaceSurface::Workspace::Support::Encoding::ParseEncodedBytes: Parse a `workspace:encode` reply into bytes
//!
//! ## Contract
//!
//! - Parse a `workspace:encode` reply into bytes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

/// Parse a `workspace:encode` reply into bytes.
pub(in crate::API::VSCode::WorkspaceSurface::Workspace) fn Fn(Value:&serde_json::Value) -> Option<Vec<u8>> {
	match Value {
		serde_json::Value::Array(Items) => {
			let Bytes:Option<Vec<u8>> = Items
				.iter()
				.map(|Item| {
					Item.as_u64().and_then(|Byte| u8::try_from(Byte).ok())
				})
				.collect();

			Bytes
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
				ParseEncodedBytes(Inner)
			} else if let Some(Inner) = Object.get("buffer") {
				ParseEncodedBytes(Inner)
			} else if let Some(serde_json::Value::Array(Items)) =
				Object.get("content")
			{
				ParseEncodedBytes(&serde_json::Value::Array(Items.clone()))
			} else {
				None
			}
		},

		_ => None,
	}
}
