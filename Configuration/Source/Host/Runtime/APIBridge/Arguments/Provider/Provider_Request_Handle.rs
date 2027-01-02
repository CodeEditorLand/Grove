//! # Host::Runtime::APIBridge::Arguments::Provider::Provider_Request_Handle: read the provider handle from the first argument of a Mountain provider request
//!
//! ## Contract
//!
//! - read the provider handle from the first argument of a Mountain provider
//!   request.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Read the provider handle from the first argument of a Mountain provider
/// request: a non-empty string, or an object carrying `handle`,
/// `providerHandle`, `viewId` or `id`.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args: &serde_json::Value,
) -> Option<String> {
	match match Args {
		serde_json::Value::Array(Items) => Items.first()?,

		serde_json::Value::Object(Object) => {
			Object
				.get("args")
				.and_then(serde_json::Value::as_array)
				.and_then(|Items| Items.first())
				.unwrap_or(Args)
		},

		_ => Args,
	} {
		serde_json::Value::String(Handle) if !Handle.is_empty() => {
			Some(Handle.clone())
		},

		serde_json::Value::Object(Object) => {
			Object
				.get("handle")
				.or_else(|| Object.get("providerHandle"))
				.or_else(|| Object.get("viewId"))
				.or_else(|| Object.get("id"))
				.and_then(serde_json::Value::as_str)
				.filter(|Handle| !Handle.is_empty())
				.map(str::to_string)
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
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
