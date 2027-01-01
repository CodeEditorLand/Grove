//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Provider::EmitEvent: Deliver one host event to every subscribed extension's guest
//!
//! ## Contract
//!
//! - Deliver one host event to every subscribed extension's guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {
	/// Deliver one host event to every subscribed extension's guest.
	pub async fn EmitEvent(
		&self,

		event: &str,

		payload: &serde_json::Value,
	) -> Vec<EventDispatchResult> {
		let Subscribers = self.GetEventSubscriptions(event).await;

		if Subscribers.is_empty() {
			return Vec::new();
		}

		let Some(Dispatcher) =
			self.event_dispatcher.read().ok().and_then(|Slot| Slot.clone())
		else {
			dev_log!(
				"extensions",
				"warn: no event dispatcher wired; event '{}' not delivered",
				event
			);

			return Vec::new();
		};

		let mut Results = Vec::new();

		for extension_id in Subscribers {
			match Dispatcher.DispatchEvent(&extension_id, event, payload).await
			{
				Ok(result) => Results.push(result),

				Err(error) => {
					Results.push(EventDispatchResult {
						delivered: false,
						duration_ms: 0,
						error: Some(error.to_string()),
						event: event.to_string(),
						extension_id,
						handler: None,
						status: None,
					});
				},
			}
		}

		Results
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
