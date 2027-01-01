//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription::RemoveSubscription: Remove one extension from an event's subscriber list
//!
//! ## Contract
//!
//! - Remove one extension from an event's subscriber list.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {

	/// Remove one extension from an event's subscriber list.
	pub(in crate::Host::Runtime::APIBridge) fn RemoveSubscription(
		&self,

		extension_id:&str,

		event:&str,
	) {
		let Subscribers =
			self.event_subscriptions.get_cloned(event).unwrap_or_default();

		let Remaining:Vec<String> = Subscribers
			.into_iter()
			.filter(|Subscriber| Subscriber != extension_id)
			.collect();

		if Remaining.is_empty() {
			let _ = self.event_subscriptions.remove(event);
		} else {
			let _ =
				self.event_subscriptions.insert(event.to_string(), Remaining);
		}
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
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		BridgeEventDispatcher as GuestEventDispatcher,
	},
	dev_log,
};
