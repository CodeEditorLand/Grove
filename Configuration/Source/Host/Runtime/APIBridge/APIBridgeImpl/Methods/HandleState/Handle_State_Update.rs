//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::HandleState::Handle_State_Update: Update a handle's mutable local state
//!
//! ## Contract
//!
//! - Update a handle's mutable local state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {

	/// Update a handle's mutable local state.
	pub(in crate::Host::Runtime::APIBridge) fn Handle_State_Update(
		&self,

		handle:&str,

		update:impl FnOnce(&mut serde_json::Value),
	) -> bool {
		let mut Updated = false;

		let mut update = Some(update);

		let _ = self.handles.scan::<String, ()>(.., |Key, Record| {
			if Key.as_str() == handle {
				if let Ok(mut State) = Record.state.lock() {
					if let Some(Update) = update.take() {
						Update(&mut *State);

						Updated = true;
					}
				}
			}

			std::ops::ControlFlow::Continue(())
		});

		Updated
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
