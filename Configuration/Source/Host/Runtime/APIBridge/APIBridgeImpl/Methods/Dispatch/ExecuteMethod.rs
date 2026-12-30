//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::ExecuteMethod: Execute an API method by dispatching to its built-in or registered
//!
//! ## Contract
//!
//! - Execute an API method by dispatching to its built-in or registered.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Execute an API method by dispatching to its built-in or registered
	/// handler.
	pub(in crate::Host::Runtime::APIBridge) async fn ExecuteMethod(
		&self,

		extension_id:&str,

		method_name:&str,

		arguments:&[serde_json::Value],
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
