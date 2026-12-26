//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Handle::Handle_Info: Read a handle's method, target id, owner and creation data
//!
//! ## Contract
//!
//! - Read a handle's method, target id, owner and creation data.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
