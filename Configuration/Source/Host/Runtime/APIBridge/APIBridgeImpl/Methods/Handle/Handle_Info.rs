//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Handle::Handle_Info: Read a handle's method, target id, owner and creation data
//!
//! ## Contract
//!
//! - Read a handle's method, target id, owner and creation data.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {

	/// Read a handle's method, target id, owner and creation data.
	pub(in crate::Host::Runtime::APIBridge) fn Handle_Info(
		&self,

		handle:&str,
	) -> Option<(String, String, String, serde_json::Value)> {
		let mut Found = None;

		let _ = self.handles.scan::<String, ()>(.., |Key, Record| {
			if Key.as_str() == handle {
				Found = Some((
					Record.method.clone(),

					Record.id.clone(),

					Record.extension_id.clone(),

					Record.data.clone(),
				));
			}

			std::ops::ControlFlow::Continue(())
		});

		Found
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
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		BridgeEventDispatcher as GuestEventDispatcher,
	},
	dev_log,
};
