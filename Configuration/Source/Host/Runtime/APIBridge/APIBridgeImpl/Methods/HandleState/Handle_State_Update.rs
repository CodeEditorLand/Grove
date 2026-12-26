//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::HandleState::Handle_State_Update: Update a handle's mutable local state
//!
//! ## Contract
//!
//! - Update a handle's mutable local state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
