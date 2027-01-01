//! # Host::Runtime::APIBridge::Session::EmptyCompletionProvider::CompletionItemProviderTrait: Completion provider placeholder impl
//!
//! ## Contract
//!
//! - Completion provider placeholder impl.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CompletionItemProviderTrait for SessionEmptyCompletionProvider {

	fn ProvideCompletionItems(
		&self,

		_document:TextDocumentIdentifier,

		_position:Position,

		_context:CompletionContext,

		_token:Option<String>,
	) -> Vec<CompletionItem> {
		Vec::new()
	}
}

use std::sync::Arc;

use anyhow::Result;

use base64::Engine;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use super::SessionEmptyCompletionProvider;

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
