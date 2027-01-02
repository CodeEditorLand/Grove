//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::ExecuteMethod: execute an API method by dispatching to its built-in or registered handler
//!
//! ## Contract
//!
//! - execute an API method by dispatching to its built-in or registered
//!   handler.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {
	/// Execute an API method by dispatching to its built-in or registered
	/// handler.
	pub(in crate::Host::Runtime::APIBridge) async fn ExecuteMethod(
		&self,

		extension_id: &str,

		method_name: &str,

		arguments: &[serde_json::Value],
	) -> Result<serde_json::Value> {
		let Entry = self
			.api_methods
			.read(method_name, |_, method_info| {
				(method_info.builtin.clone(), method_info.handler.clone())
			})
			.ok_or_else(|| {
				anyhow::anyhow!("Method not registered: {}", method_name)
			})?;

		if let Some(Builtin) = Entry.0 {
			return self
				.DispatchBuiltin(extension_id, Builtin.as_ref(), arguments)
				.await;
		}

		match Entry.1 {
			Some(handler) => handler(extension_id, arguments),

			None => {
				Err(anyhow::anyhow!("Method '{}' has no handler", method_name))
			},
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
