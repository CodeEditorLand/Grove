//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Handle::RetainHandle: Retain one namespace `Disposable` under a fresh handle id
//!
//! ## Contract
//!
//! - Retain one namespace `Disposable` under a fresh handle id.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Retain one namespace `Disposable` under a fresh handle id.
	pub(in crate::Host::Runtime::APIBridge) fn RetainHandle(
		&self,

		extension_id:&str,

		method:&str,

		id:&str,

		disposable:Disposable,

		data:serde_json::Value,
	) -> String {
		let Handle = format!("{}-{}", method, uuid::Uuid::new_v4());

		let _ = self.handles.insert(
			Handle.clone(),
			BridgeHandle {
				data:data.clone(),
				disposable,
				extension_id:extension_id.to_string(),
				id:id.to_string(),
				method:method.to_string(),
				state:Arc::new(std::sync::Mutex::new(data)),
			},
		);

		Handle
	}
}

use crate::Host::Runtime::APIBridge::APIBridgeImpl::Struct;

use crate::Host::Runtime::APIBridge::Session::BridgeHandle::Struct as BridgeHandle;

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
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{EventDispatchResult::Struct as EventDispatchResult, Struct as GuestEventDispatcher},
	dev_log,
};
