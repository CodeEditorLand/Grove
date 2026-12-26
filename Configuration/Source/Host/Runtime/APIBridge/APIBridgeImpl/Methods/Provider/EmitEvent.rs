//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Provider::EmitEvent: Deliver one host event to every subscribed extension's guest
//!
//! ## Contract
//!
//! - Deliver one host event to every subscribed extension's guest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Deliver one host event to every subscribed extension's guest.
	pub async fn EmitEvent(
		&self,

		event:&str,

		payload:&serde_json::Value,
	) -> Vec<EventDispatchResult> {
		let Subscribers = self.GetEventSubscriptions(event).await;

		if Subscribers.is_empty() {
			return Vec::new();
		}

		let Dispatcher =
			self.event_dispatcher.read().ok().and_then(|Slot| Slot.clone());

		let Some(Dispatcher) = Dispatcher else {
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
						delivered:false,
						duration_ms:0,
						error:Some(error.to_string()),
						event:event.to_string(),
						extension_id,
						handler:None,
						status:None,
					});
				},
			}
		}

		Results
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
