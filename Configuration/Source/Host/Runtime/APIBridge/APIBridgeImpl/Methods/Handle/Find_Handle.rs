//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Handle::Find_Handle: Find the live handle created for `method` with target id `id`
//!
//! ## Contract
//!
//! - Find the live handle created for `method` with target id `id`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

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
