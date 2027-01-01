//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Session::UpdateContext: Update an API context
//!
//! ## Contract
//!
//! - Update an API context.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {

	/// Update an API context
	pub async fn UpdateContext(&self, context:APIContext) -> Result<()> {
		let _ = self.contexts.insert(context.context_id.clone(), context);

		// Refresh the active context count after the upsert
		let mut Active = 0usize;

		let _ = self.contexts.scan::<String, ()>(.., |_, _| {
			Active += 1;

			std::ops::ControlFlow::Continue(())
		});

		let mut stats = self.stats.write().await;

		stats.active_contexts = Active;

		Ok(())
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
	Host::Runtime::APIBridge::{
		APIBridgeImpl::APIBridgeAPIBridgeImpl,
		Session::APIContext::SessionAPIContext as APIContext,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		BridgeEventDispatcher as GuestEventDispatcher,
	},
	dev_log,
};
