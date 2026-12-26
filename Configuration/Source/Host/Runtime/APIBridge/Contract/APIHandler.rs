//! # Host::Runtime::APIBridge::Contract::APIHandler: Handler registered for one API method: `(extension_id, args) -> value`
//!
//! ## Contract
//!
//! - Handler registered for one API method: `(extension_id, args) -> value`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Handler registered for one API method: `(extension_id, args) -> value`.
pub type Type = Arc<
	dyn Fn(&str, &[serde_json::Value]) -> Result<serde_json::Value>
		+ Send
		+ Sync,

>;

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
