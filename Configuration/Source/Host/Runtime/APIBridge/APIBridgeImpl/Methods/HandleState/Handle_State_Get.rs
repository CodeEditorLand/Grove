//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::HandleState::Handle_State_Get: Read a handle's mutable local state
//!
//! ## Contract
//!
//! - Read a handle's mutable local state.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Read a handle's mutable local state.
	pub(in crate::Host::Runtime::APIBridge) fn Handle_State_Get(
		&self,

		handle:&str,
	) -> Option<serde_json::Value> {
		let mut Found = None;

		let _ = self.handles.scan::<String, ()>(.., |Key, Record| {
			if Key.as_str() == handle {
				if let Ok(State) = Record.state.lock() {
					Found = Some((*State).clone());
				}
			}

			std::ops::ControlFlow::Continue(())
		});

		Found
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
