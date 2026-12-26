//! # Host::Runtime::APIBridge::Session::EmptyCompletionProvider::CompletionItemProviderTrait: Completion provider placeholder impl
//!
//! ## Contract
//!
//! - Completion provider placeholder impl.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CompletionItemProviderTrait for Struct {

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

use bbtree::BBTreeMap;

use anyhow::Result;

use base64::Engine;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use super::Struct;

use crate::{
	API::{
		Types::{
			Completion::CompletionItem::Struct as CompletionItem,
			Document::TextDocumentIdentifier::Struct as TextDocumentIdentifier,
			Geometry::Position::Struct as Position,
		},
		VSCode::{
			Contract::{
				Disposable::Struct as Disposable,
				DocumentSelector::Type as DocumentSelector,
			},
			ExtensionSurface::VSCodeAPI::Struct as VSCodeAPI,
			LanguageSurface::CompletionItemProvider::{
				CompletionContext::Struct as CompletionContext,
				CompletionItemProvider::Trait as CompletionItemProviderTrait,
			},
			WorkspaceSurface::Workspace::WorkspaceFolder::Struct as WorkspaceFolder,
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
