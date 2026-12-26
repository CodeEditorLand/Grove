//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Session::Invoke_Guest: Call the extension guest's `on_request` directly with a request
//!
//! ## Contract
//!
//! - Call the extension guest's `on_request` directly with a request.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Call the extension guest's `on_request` directly with a request
	/// envelope. Returns `Ok(None)` when no dispatcher or guest handler exists.
	pub(in crate::Host::Runtime::APIBridge) async fn Invoke_Guest(
		&self,

		extension_id:&str,

		request:&serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		let Dispatcher =
			self.event_dispatcher.read().ok().and_then(|Slot| Slot.clone());

		let Some(Dispatcher) = Dispatcher else {
			return Ok(None);
		};

		Dispatcher.CallGuest(extension_id, request).await
	}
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
	Host::Runtime::APIBridge::APIBridgeImpl::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
