//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription::GetEventSubscriptions: Extensions subscribed to one event method
//!
//! ## Contract
//!
//! - Extensions subscribed to one event method.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Extensions subscribed to one event method.
	pub async fn GetEventSubscriptions(&self, event:&str) -> Vec<String> {
		self.event_subscriptions
			.read(event, |_, Subscribers| Subscribers.clone())
			.unwrap_or_default()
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
