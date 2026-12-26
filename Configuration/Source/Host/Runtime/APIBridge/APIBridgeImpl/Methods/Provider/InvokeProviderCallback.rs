//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Provider::InvokeProviderCallback: Route a provider callback to the extension that registered it
//!
//! ## Contract
//!
//! - Route a provider callback to the extension that registered it.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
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
		let Key = format!("{}:{}", provider, id);

		let Some(extension_id) = self
			.provider_registrations
			.get_cloned(&Key)
			.and_then(|Owners| Owners.into_iter().last())
		else {
			return Ok(None);
		};

		let Dispatcher =
			self.event_dispatcher.read().ok().and_then(|Slot| Slot.clone());

		let Some(Dispatcher) = Dispatcher else {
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
