//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Handle::Resolve_Handle_ID: Resolve a handle (or a bare id) to the id it was created for
//!
//! ## Contract
//!
//! - Resolve a handle (or a bare id) to the id it was created for.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {

	/// Resolve a handle (or a bare id) to the id it was created for.
	pub(in crate::Host::Runtime::APIBridge) fn Resolve_Handle_ID(
		&self,

		handle_or_id:&str,
	) -> String {
		let mut Resolved = handle_or_id.to_string();

		let _ = self.handles.scan::<String, ()>(.., |Key, Record| {
			if Key.as_str() == handle_or_id {
				Resolved = Record.id.clone();
			}

			std::ops::ControlFlow::Continue(())
		});

		Resolved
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
