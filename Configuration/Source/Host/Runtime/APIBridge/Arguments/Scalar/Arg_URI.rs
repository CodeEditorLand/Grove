//! # Host::Runtime::APIBridge::Arguments::Scalar::Arg_URI: Extract a URI argument: a string or an object with `uri`/`fsPath`/`path`
//!
//! ## Contract
//!
//! - Extract a URI argument: a string or an object with `uri`/`fsPath`/`path`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract a URI argument: a string or an object with `uri`/`fsPath`/`path`.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],

	Index:usize,

	Method:&str,
) -> Result<String> {

	match Args.get(Index) {
		Some(serde_json::Value::String(URI)) => Ok(URI.clone()),

		Some(serde_json::Value::Object(Object)) => {
			Object
				.get("uri")
				.or_else(|| Object.get("fsPath"))
				.or_else(|| Object.get("path"))
				.and_then(serde_json::Value::as_str)
				.map(String::from)
				.ok_or_else(|| {
					anyhow::anyhow!("{} needs a uri argument {}", Method, Index)
				})
		},

		_ => {
			Err(anyhow::anyhow!(
				"{} needs a string or object argument {}",

				Method,

				Index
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
