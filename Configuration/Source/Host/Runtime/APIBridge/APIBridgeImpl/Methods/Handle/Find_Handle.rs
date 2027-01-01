//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Handle::Find_Handle: Find the live handle created for `method` with target id `id`
//!
//! ## Contract
//!
//! - Find the live handle created for `method` with target id `id`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {

	/// Find the live handle created for `method` with target id `id`.
	pub(in crate::Host::Runtime::APIBridge) fn Find_Handle(
		&self,

		method:&str,

		id:&str,
	) -> Option<String> {
		let mut Found = None;

		let _ = self.handles.scan::<String, ()>(.., |Key, Record| {
			if Found.is_none()

				&& Record.method.as_str() == method
				&& Record.id.as_str() == id
			{
				Found = Some(Key.clone());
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
