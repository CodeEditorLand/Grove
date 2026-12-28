//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration::UnregisterMethod: Unregister an API method
//!
//! ## Contract
//!
//! - Unregister an API method.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Unregister an API method
	pub async fn UnregisterMethod(&self, name:&str) -> Result<bool> {
		let removed = self.api_methods.remove(name).is_some();

		if removed {
			dev_log!("extensions", "Unregistered API method: {}", name);
		}

		Ok(removed)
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
