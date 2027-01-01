//! # Host::Runtime::APIBridge::Arguments::Document::Arg_Handles: Extract one or many handle ids from a dispose argument
//!
//! ## Contract
//!
//! - Extract one or many handle ids from a dispose argument.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract one or many handle ids from a dispose argument.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],
) -> Vec<String> {

	match Args.first() {
		Some(serde_json::Value::String(Handle)) => vec![Handle.clone()],

		Some(serde_json::Value::Array(Items)) => {
			Items
				.iter()
				.filter_map(|Item| {
					match Item {
						serde_json::Value::String(Handle) => {
							Some(Handle.clone())
						},

						serde_json::Value::Object(Object) => {
							Object
								.get("handle")
								.or_else(|| Object.get("id"))
								.and_then(serde_json::Value::as_str)
								.map(String::from)
						},

						_ => None,
					}
				})
				.collect()
		},

		Some(serde_json::Value::Object(Object)) => {
			Object
				.get("handle")
				.or_else(|| Object.get("id"))
				.and_then(serde_json::Value::as_str)
				.map(|Handle| vec![Handle.to_string()])
				.unwrap_or_default()
		},

		_ => Vec::new(),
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
