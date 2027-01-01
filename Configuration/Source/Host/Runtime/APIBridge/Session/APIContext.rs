//! # Host::Runtime::APIBridge::Session::APIContext: API context representing an extension's API session
//!
//! ## Contract
//!
//! - API context representing an extension's API session.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// API context representing an extension's API session
#[derive(Debug, Clone)]
pub struct SessionAPIContext {
	/// Extension ID
	pub extension_id: String,

	/// Context ID
	pub context_id: String,

	/// Workspace folder
	pub workspace_folder: Option<String>,

	/// Active editor
	pub active_editor: Option<String>,

	/// Selection ranges
	pub selections: Vec<Selection>,

	/// Context creation timestamp
	pub created_at: u64,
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
	Host::Runtime::APIBridge::Session::Selection::SessionSelection as Selection,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
