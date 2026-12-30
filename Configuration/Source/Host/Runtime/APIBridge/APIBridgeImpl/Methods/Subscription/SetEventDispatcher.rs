//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription::SetEventDispatcher: Wire or clear the live-guest event dispatcher
//!
//! ## Contract
//!
//! - Wire or clear the live-guest event dispatcher.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Wire or clear the live-guest event dispatcher.
	pub fn SetEventDispatcher(
		&self,

		dispatcher:Option<Arc<GuestEventDispatcher>>,
	) {
		if let Ok(mut Slot) = self.event_dispatcher.write() {
			*Slot = dispatcher;
		}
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
