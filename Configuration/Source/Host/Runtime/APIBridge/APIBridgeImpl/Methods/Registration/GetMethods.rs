//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration::GetMethods: Get registered API methods
//!
//! ## Contract
//!
//! - Get registered API methods.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {
	/// Get registered API methods
	pub async fn GetMethods(&self) -> Vec<APIMethodInfo> {
		let mut Methods = Vec::new();

		let _ = self.api_methods.scan::<String, ()>(.., |_, m| {
			Methods.push(APIMethodInfo {
				builtin: m.builtin.clone(),

				call_count: m.call_count,

				description: m.description.clone(),

				handler: m.handler.clone(),

				is_async: m.is_async,

				name: m.name.clone(),

				parameters: m.parameters.clone(),

				returns: m.returns.clone(),

				total_time_us: m.total_time_us,
			});

			std::ops::ControlFlow::Continue(())
		});

		Methods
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
		Contract::APIMethodInfo::ContractAPIMethodInfo as APIMethodInfo,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
