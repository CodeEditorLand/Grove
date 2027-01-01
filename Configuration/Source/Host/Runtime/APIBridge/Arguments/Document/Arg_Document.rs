//! # Host::Runtime::APIBridge::Arguments::Document::Arg_Document: Extract a URI and language id from a document argument
//!
//! ## Contract
//!
//! - Extract a URI and language id from a document argument.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract a URI and language id from a document argument.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],

	Index:usize,
) -> (String, String) {

	match Args.get(Index) {
		Some(serde_json::Value::String(URI)) => (URI.clone(), String::new()),

		Some(serde_json::Value::Object(Object)) => {
			let URI = Object
				.get("uri")
				.and_then(|URI| {
					match URI {
						serde_json::Value::String(Text) => Some(Text.clone()),

						serde_json::Value::Object(Map) => {
							Map.get("fsPath")
								.or_else(|| Map.get("path"))
								.and_then(serde_json::Value::as_str)
								.map(String::from)
						},

						_ => None,
					}
				})
				.unwrap_or_default();

			(
				URI,

				Object
					.get("languageId")
					.or_else(|| Object.get("language"))
					.and_then(serde_json::Value::as_str)
					.unwrap_or("")
					.to_string(),
			)
		},

		_ => (String::new(), String::new()),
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
