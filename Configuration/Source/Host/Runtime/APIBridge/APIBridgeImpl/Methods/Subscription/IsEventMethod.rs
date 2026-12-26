//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription::IsEventMethod: Whether `method` is an event subscription built-in
//!
//! ## Contract
//!
//! - Whether `method` is an event subscription built-in.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Whether `method` is an event subscription built-in.
	pub(in crate::Host::Runtime::APIBridge) fn IsEventMethod(
		method:&str,
	) -> bool {
		method.contains(".onDid") || method.contains(".onWill")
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
