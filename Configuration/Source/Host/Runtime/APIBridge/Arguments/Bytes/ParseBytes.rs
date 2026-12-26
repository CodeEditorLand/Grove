//! # Host::Runtime::APIBridge::Arguments::Bytes::ParseBytes: Parse a byte payload from an array, base64 string or object
//!
//! ## Contract
//!
//! - Parse a byte payload from an array, base64 string or object.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Parse a byte payload from an array, base64 string or object.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Value:&serde_json::Value,

	Method:&str,
) -> Result<Vec<u8>> {

	match Value {
		serde_json::Value::Array(Items) => {
			Items
				.iter()
				.map(|Item| {
					Item.as_u64()
						.and_then(|Byte| u8::try_from(Byte).ok())
						.ok_or_else(|| {
							anyhow::anyhow!(
								"{}: byte array contains a non-byte value",

								Method
							)
						})
				})
				.collect()
		},

		serde_json::Value::String(Text) => {
			base64::engine::general_purpose::STANDARD.decode(Text).map_err(
				|e| anyhow::anyhow!("{}: invalid base64: {}", Method, e),
			)
		},

		serde_json::Value::Object(Object) => {
			if let Some(serde_json::Value::String(Text)) = Object.get("base64")

			{
				base64::engine::general_purpose::STANDARD.decode(Text).map_err(
					|e| anyhow::anyhow!("{}: invalid base64: {}", Method, e),
				)
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("contentBase64")

			{
				base64::engine::general_purpose::STANDARD.decode(Text).map_err(
					|e| anyhow::anyhow!("{}: invalid base64: {}", Method, e),
				)
			} else if let Some(Inner) = Object.get("bytes") {
				Fn(Inner, Method)
			} else if let Some(Inner) = Object.get("buffer") {
				Fn(Inner, Method)
			} else if let Some(Inner) = Object.get("content") {
				Fn(Inner, Method)
			} else if let Some(serde_json::Value::String(Text)) =
				Object.get("data")

			{
				base64::engine::general_purpose::STANDARD.decode(Text).map_err(
					|e| anyhow::anyhow!("{}: invalid base64: {}", Method, e),
				)
			} else {
				Err(anyhow::anyhow!(
					"{}: object has no base64/bytes/data/content field",

					Method
				))
			}
		},

		_ => {
			Err(anyhow::anyhow!(
				"{} needs a byte array, base64 string or object",

				Method
			))
		},
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use anyhow::Result;

use base64::Engine;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	API::{
		Types::{
			Completion::CompletionItem::Struct as CompletionItem,
			Document::TextDocumentIdentifier::Struct as TextDocumentIdentifier,
			Geometry::Position::Struct as Position,
		},
		VSCode::{
			Contract::{
				Disposable::Struct as Disposable,
				DocumentSelector::Type as DocumentSelector,
			},
			ExtensionSurface::VSCodeAPI::Struct as VSCodeAPI,
			LanguageSurface::CompletionItemProvider::{
				CompletionContext::Struct as CompletionContext,
				CompletionItemProvider::Trait as CompletionItemProviderTrait,
			},
			WorkspaceSurface::Workspace::WorkspaceFolder::Struct as WorkspaceFolder,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
