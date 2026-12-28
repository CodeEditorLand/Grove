//! # Host::Runtime::APIBridge::Session::Selection: Text selection range
//!
//! ## Contract
//!
//! - Text selection range.
//!
//! ## Limits
//!
//! - See the item contract below for details.

pub mod Default;

/// Text selection range
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// Starting line number (0-based)
	pub start_line:u32,

	/// Starting character offset (0-based)
	pub start_character:u32,

	/// Ending line number (0-based)
	pub end_line:u32,

	/// Ending character offset (0-based)
	pub end_character:u32,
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
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
