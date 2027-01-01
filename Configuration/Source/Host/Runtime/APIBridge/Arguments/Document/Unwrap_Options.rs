//! # Host::Runtime::APIBridge::Arguments::Document::Unwrap_Options: Unwrap a dialog options argument: either the options object itself or a
//!
//! ## Contract
//!
//! - Unwrap a dialog options argument: either the options object itself or a.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Unwrap a dialog options argument: either the options object itself or a
/// `{ options: ... }` wrapper.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],
) -> serde_json::Value {

	match Args.first() {
		Some(serde_json::Value::Object(Object)) => {
			Object
				.get("options")
				.cloned()
				.unwrap_or_else(|| serde_json::Value::Object(Object.clone()))
		},

		Some(Value) => Value.clone(),

		None => serde_json::Value::Null,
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
