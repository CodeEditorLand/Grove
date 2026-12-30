//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription::RemoveProviderRegistration: Remove one provider registration key when it still belongs to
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

impl Struct {

	/// Remove one extension's provider registration route under `method:id`.
	pub(in crate::Host::Runtime::APIBridge) fn RemoveProviderRegistration(
		&self,

		method:&str,

		id:&str,

		extension_id:&str,
	) {
		let Key = format!("{}:{}", method, id);

		let Some(Owners) = self.provider_registrations.get_cloned(&Key) else {
			return;
		};

		if !Owners.iter().any(|Owner| Owner.as_str() == extension_id) {
			return;
		}

		let Remaining:Vec<String> = Owners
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
