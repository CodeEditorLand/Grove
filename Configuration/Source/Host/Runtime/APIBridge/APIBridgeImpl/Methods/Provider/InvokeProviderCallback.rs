//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Provider::InvokeProviderCallback: Route a provider callback to the extension that registered it
//!
//! ## Contract
//!
//! - Route a provider callback to the extension that registered it.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {

	/// Route a provider callback to the extension that registered it.
	///
	/// `provider` is the registration built-in name (for example
	/// `window.registerTreeDataProvider`) and `id` the registered view/provider
	/// id. When several extensions registered under the same key, the most
	/// recent registrant is routed. Returns `Ok(None)` when no registration or
	/// no dispatcher is known.
	pub async fn InvokeProviderCallback(
		&self,

		provider:&str,

		id:&str,

		callback:&str,

		args:serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		let Some(extension_id) = self.Provider_Owner(provider, id) else {
			return Ok(None);
		};

		let Some(Dispatcher) =
			self.event_dispatcher.read().ok().and_then(|Slot| Slot.clone())

		else {
			dev_log!(
				"extensions",

				"warn: no event dispatcher wired; provider '{}' callback '{}' \
				 not delivered",
				provider,

				callback
			);

			return Ok(None);
		};

		Dispatcher
			.CallProvider(&extension_id, provider, id, callback, args)
			.await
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
