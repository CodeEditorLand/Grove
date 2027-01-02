//! # Host::Runtime::APIBridge::Arguments::Document::Arg_Items: extract an item argument as JSON values: a single string/object or an array of items
//!
//! ## Contract
//!
//! - extract an item argument as JSON values: a single string/object or an
//!   array of items.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract an item argument as JSON values: a single string/object or an
/// array of items. Keeps object fields (description, detail, picked) intact
/// for `quickInput:showQuickPick`.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args: &[serde_json::Value],

	Index: usize,
) -> Vec<serde_json::Value> {
	match Args.get(Index) {
		Some(serde_json::Value::Array(Items)) => Items.clone(),

		Some(serde_json::Value::String(_))
		| Some(serde_json::Value::Object(_)) => vec![Args[Index].clone()],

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
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
