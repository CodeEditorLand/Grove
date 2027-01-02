//! # Host::Runtime::APIBridge::Arguments::Provider::Provider_Request_Arguments: normalize a Mountain provider request's arguments into the positional array passed to the guest
//!
//! ## Contract
//!
//! - normalize a Mountain provider request's arguments into the positional
//!   array passed to the guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Normalize a Mountain provider request's arguments into the positional
/// array passed to the guest: an array is kept, an object with an `args`
/// array uses it, and any other value is wrapped in a one-element array.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args: &serde_json::Value,
) -> serde_json::Value {
	match Args {
		serde_json::Value::Array(Items) => {
			serde_json::Value::Array(Items.clone())
		},

		serde_json::Value::Object(Object) => {
			match Object.get("args") {
				Some(serde_json::Value::Array(Items)) => {
					serde_json::Value::Array(Items.clone())
				},

				_ => serde_json::Value::Array(vec![Args.clone()]),
			}
		},

		Other => serde_json::Value::Array(vec![Other.clone()]),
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
