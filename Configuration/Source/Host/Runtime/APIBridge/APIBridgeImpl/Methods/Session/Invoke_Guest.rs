//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Session::Invoke_Guest: call the extension guest's `on_request` directly with a request envelope
//!
//! ## Contract
//!
//! - call the extension guest's `on_request` directly with a request
//!   envelope.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {
	/// Call the extension guest's `on_request` directly with a request
	/// envelope. Returns `Ok(None)` when no dispatcher or guest handler exists.
	pub(in crate::Host::Runtime::APIBridge) async fn Invoke_Guest(
		&self,

		extension_id: &str,

		request: &serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		let Some(Dispatcher) =
			self.event_dispatcher.read().ok().and_then(|Slot| Slot.clone())
		else {
			return Ok(None);
		};

		Dispatcher.CallGuest(extension_id, request).await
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
	Host::Runtime::APIBridge::APIBridgeImpl::APIBridgeAPIBridgeImpl,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
