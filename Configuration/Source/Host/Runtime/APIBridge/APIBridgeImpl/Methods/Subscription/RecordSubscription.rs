//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription::RecordSubscription: Record one extension's subscription to an event built-in
//!
//! ## Contract
//!
//! - Record one extension's subscription to an event built-in.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Record one extension's subscription to an event built-in.
	pub(in crate::Host::Runtime::APIBridge) fn RecordSubscription(
		&self,

		extension_id:&str,

		event:&str,
	) {
		let Extension = extension_id.to_string();

		let _ = self.event_subscriptions.update_or_insert(
			event.to_string(),

			vec![Extension.clone()],

			|_, List, Fresh| {
				let _ = Fresh;

				if !List.contains(&Extension) {
					List.push(Extension.clone());
				}
			},
		);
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
