//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Handle::Resolve_Handle_ID: Resolve a handle (or a bare id) to the id it was created for
//!
//! ## Contract
//!
//! - Resolve a handle (or a bare id) to the id it was created for.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
