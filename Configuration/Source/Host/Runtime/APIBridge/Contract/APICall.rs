//! # Host::Runtime::APIBridge::Contract::APICall: VS Code API call representation
//!
//! ## Contract
//!
//! - VS Code API call representation.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// VS Code API call representation
pub struct Struct {

	/// Extension ID
	pub(in crate::Host::Runtime::APIBridge) extension_id:String,

	/// API method
	pub(in crate::Host::Runtime::APIBridge) api_method:String,

	/// Arguments
	pub(in crate::Host::Runtime::APIBridge) arguments:Vec<serde_json::Value>,

	/// Timestamp
	pub(in crate::Host::Runtime::APIBridge) timestamp:u64,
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
