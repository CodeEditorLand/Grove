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

use anyhow::Result;

use base64::Engine;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	API::{
		Types::{
			Completion::CompletionItem::CompletionCompletionItem as CompletionItem,
			Document::TextDocumentIdentifier::DocumentTextDocumentIdentifier as TextDocumentIdentifier,
			Geometry::Position::GeometryPosition as Position,
		},
		VSCode::{
			Contract::{
				Disposable::ContractDisposable as Disposable,
				DocumentSelector::ContractDocumentSelector as DocumentSelector,
			},
			ExtensionSurface::VSCodeAPI::ExtensionSurfaceVSCodeAPI as VSCodeAPI,
			LanguageSurface::CompletionItemProvider::{
				CompletionContext::CompletionItemProviderCompletionContext as CompletionContext,
				CompletionItemProvider::CompletionItemProviderCompletionItemProvider as CompletionItemProviderTrait,
			},
			WorkspaceSurface::Workspace::WorkspaceFolder::WorkspaceWorkspaceFolder as WorkspaceFolder,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		BridgeEventDispatcher as GuestEventDispatcher,
	},
	dev_log,
};
