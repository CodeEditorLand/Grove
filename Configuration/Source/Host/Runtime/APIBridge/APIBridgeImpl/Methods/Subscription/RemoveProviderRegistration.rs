//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription::RemoveProviderRegistration: remove one extension's provider registration under `method:id`
//!
//! ## Contract
//!
//! - Remove one extension's provider registration route under `method:id`. Only
//!   `extension_id`'s entry is removed from the key's ordered owner list; other
//!   extensions registered under the same key stay routable. The key is pruned
//!   when its last owner is removed. A missing key or an extension not in the
//!   list is a no-op.
//!
//! ## Limits
//!
//! - Other owners of the same key are left untouched; the most recent remaining
//!   owner becomes the routed one.

impl APIBridgeAPIBridgeImpl {
	/// Remove one extension's provider registration route under `method:id`.
	pub(in crate::Host::Runtime::APIBridge) fn RemoveProviderRegistration(
		&self,

		method: &str,

		id: &str,

		extension_id: &str,
	) {
		let Key = format!("{}:{}", method, id);

		let Some(Owners) = self.provider_registrations.get_cloned(&Key) else {
			return;
		};

		if !Owners.iter().any(|Owner| Owner.as_str() == extension_id) {
			return;
		}

		let Remaining: Vec<String> = Owners
			.into_iter()
			.filter(|Owner| Owner.as_str() != extension_id)
			.collect();

		if Remaining.is_empty() {
			let _ = self.provider_registrations.remove(&Key);
		} else {
			let _ = self.provider_registrations.insert(Key, Remaining);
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
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
