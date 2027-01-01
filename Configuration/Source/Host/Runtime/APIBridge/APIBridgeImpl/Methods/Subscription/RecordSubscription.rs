//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription::RecordSubscription: Record one extension's subscription to an event built-in
//!
//! ## Contract
//!
//! - Record one extension's subscription to an event built-in.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {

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
