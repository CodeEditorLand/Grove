//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Session::RemoveContext: Remove an API context
//!
//! ## Contract
//!
//! - Remove an API context.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Remove an API context
	pub async fn RemoveContext(&self, context_id:&str) -> Result<bool> {
		let removed = self.contexts.remove(context_id).is_some();

		if removed {
			let mut Active = 0usize;

			let _ = self.contexts.scan::<String, ()>(.., |_, _| {
				Active += 1;

				std::ops::ControlFlow::Continue(())
			});

			let mut stats = self.stats.write().await;

			stats.active_contexts = Active;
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
