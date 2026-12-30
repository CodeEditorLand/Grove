//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription::RemoveSubscription: Remove one extension from an event's subscriber list
//!
//! ## Contract
//!
//! - Remove one extension from an event's subscriber list.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
