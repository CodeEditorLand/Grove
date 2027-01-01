//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Handle::RetainHandle: Retain one namespace `Disposable` under a fresh handle id
//!
//! ## Contract
//!
//! - Retain one namespace `Disposable` under a fresh handle id.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {
	/// Retain one namespace `Disposable` under a fresh handle id.
	pub(in crate::Host::Runtime::APIBridge) fn RetainHandle(
		&self,

		extension_id: &str,

		method: &str,

		id: &str,

		disposable: Disposable,

		data: serde_json::Value,
	) -> String {
		let Handle = format!("{}-{}", method, Hosted::Identity::UUID::Mint());

		let _ = self.handles.insert(
			Handle.clone(),
			BridgeHandle {
				data: data.clone(),
				disposable,
				extension_id: extension_id.to_string(),
				id: id.to_string(),
				method: method.to_string(),
				state: Arc::new(std::sync::Mutex::new(data)),
			},
		);

		Handle
	}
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
	Host::Runtime::APIBridge::{
		APIBridgeImpl::APIBridgeAPIBridgeImpl,
		Session::BridgeHandle::SessionBridgeHandle as BridgeHandle,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
