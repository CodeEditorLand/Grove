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
pub struct ContractAPICall {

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
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		BridgeEventDispatcher as GuestEventDispatcher,
	},
	dev_log,
};
