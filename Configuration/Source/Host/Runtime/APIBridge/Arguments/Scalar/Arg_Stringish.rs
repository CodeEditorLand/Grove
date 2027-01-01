//! # Host::Runtime::APIBridge::Arguments::Scalar::Arg_Stringish: Extract a string or array-of-strings argument as `Option<String>`
//!
//! ## Contract
//!
//! - Extract a string or array-of-strings argument as `Option<String>`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract a string or array-of-strings argument as `Option<String>`.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],

	Index:usize,
) -> Option<String> {

	match Args.get(Index) {
		Some(serde_json::Value::String(Text)) => Some(Text.clone()),

		Some(serde_json::Value::Array(Items)) => {
			let Parts:Vec<String> = Items
				.iter()
				.filter_map(|Item| Item.as_str().map(String::from))
				.collect();

			if Parts.is_empty() { None } else { Some(Parts.join(",")) }
		},

		_ => None,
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
