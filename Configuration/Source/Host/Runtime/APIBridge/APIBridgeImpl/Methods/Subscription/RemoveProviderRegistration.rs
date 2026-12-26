//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription::RemoveProviderRegistration: Remove one provider registration key when it still belongs to
//!
//! ## Contract
//!
//! - Remove one provider registration key when it still belongs to.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Remove one provider registration key when it still belongs to
	/// `extension_id`.
	pub(in crate::Host::Runtime::APIBridge) fn RemoveProviderRegistration(
		&self,

		method:&str,

		id:&str,

		extension_id:&str,
	) {
		let Key = format!("{}:{}", method, id);

		if self.provider_registrations.get_cloned(&Key).as_deref()

			== Some(extension_id)

		{
			let _ = self.provider_registrations.remove(&Key);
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
