//! # Host::Runtime::APIBridge::Session::BridgeHandle: One live handle returned to an extension by a create/register built-in
//!
//! ## Contract
//!
//! - One live handle returned to an extension by a create/register built-in.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// One live handle returned to an extension by a create/register built-in.
pub(in crate::Host::Runtime::APIBridge) struct SessionBridgeHandle {
	/// Built-in method that created the handle.
	pub(in crate::Host::Runtime::APIBridge) method: String,

	/// Extension that owns the handle.
	pub(in crate::Host::Runtime::APIBridge) extension_id: String,

	/// The view/provider/command id the handle was created for.
	pub(in crate::Host::Runtime::APIBridge) id: String,

	/// Namespace registration to dispose when the handle is disposed.
	pub(in crate::Host::Runtime::APIBridge) disposable: Disposable,

	/// Creation data exposed to per-object built-ins (name, view id, options).
	pub(in crate::Host::Runtime::APIBridge) data: serde_json::Value,

	/// Mutable local state for per-object built-ins (items, visibility,
	/// value).
	pub(in crate::Host::Runtime::APIBridge) state:
		Arc<std::sync::Mutex<serde_json::Value>>,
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
