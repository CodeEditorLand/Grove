//! # Host::Runtime::APIBridge::Contract::APICallRequest: API call request from an extension
//!
//! ## Contract
//!
//! - API call request from an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// API call request from an extension
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// Extension ID
	pub extension_id:String,

	/// API method being called
	pub api_method:String,

	/// Function arguments
	pub arguments:Vec<serde_json::Value>,

	/// Correlation ID for async calls
	pub correlation_id:Option<String>,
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
