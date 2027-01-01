//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Session::CreateContext: Create an API context for an extension
//!
//! ## Contract
//!
//! - Create an API context for an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {
	/// Create an API context for an extension
	pub async fn CreateContext(
		&self,

		extension_id: &str,
	) -> Result<APIContext> {
		let context_id =
			format!("{}-{}", extension_id, Hosted::Identity::UUID::Mint());

		let context = APIContext {
			active_editor: None,

			context_id: context_id.clone(),

			created_at: Hosted::Time::Now_Seconds::Fn(),

			extension_id: extension_id.to_string(),

			selections: Vec::new(),

			workspace_folder: None,
		};

		let _ = self.contexts.insert(context_id.clone(), context.clone());

		// Update stats
		let mut Active = 0usize;

		let _ = self.contexts.scan::<String, ()>(.., |_, _| {
			Active += 1;

			std::ops::ControlFlow::Continue(())
		});

		let mut stats = self.stats.write().await;

		stats.active_contexts = Active;

		dev_log!(
			"extensions",
			"Created API context for extension: {}",
			extension_id
		);

		Ok(context)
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
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
