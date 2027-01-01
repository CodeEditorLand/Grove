//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Registration::RegisterMethod: Register a custom API method
//!
//! ## Contract
//!
//! - Register a custom API method.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {
	/// Register a custom API method
	pub async fn RegisterMethod(
		&self,

		name: &str,

		description: &str,

		parameters: Option<serde_json::Value>,

		returns: Option<serde_json::Value>,

		is_async: bool,

		handler: Option<
			Arc<
				dyn Fn(&str, &[serde_json::Value]) -> Result<serde_json::Value>
					+ Send
					+ Sync,
			>,
		>,
	) -> Result<()> {
		if self.api_methods.contains_key(name) {
			dev_log!(
				"extensions",
				"warn: API method already registered: {}",
				name
			);
		}

		let _ = self.api_methods.insert(
			name.to_string(),
			APIMethodInfo {
				builtin: None,

				call_count: 0,

				description: Cow::Owned(description.to_string()),

				handler,

				is_async,

				name: Cow::Owned(name.to_string()),

				parameters,

				returns,

				total_time_us: 0,
			},
		);

		dev_log!("extensions", "Registered API method: {}", name);

		Ok(())
	}
}

use std::{borrow::Cow, sync::Arc};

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
