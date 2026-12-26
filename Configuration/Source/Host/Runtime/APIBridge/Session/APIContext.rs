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
pub struct Struct {

	/// Extension ID
	pub extension_id:String,

	/// Context ID
	pub context_id:String,

	/// Workspace folder
	pub workspace_folder:Option<String>,

	/// Active editor
	pub active_editor:Option<String>,

	/// Selection ranges
	pub selections:Vec<Selection>,

	/// Context creation timestamp
	pub created_at:u64,
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use anyhow::Result;

use base64::Engine;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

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
	Host::Runtime::APIBridge::Session::Selection::Struct as Selection,
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
