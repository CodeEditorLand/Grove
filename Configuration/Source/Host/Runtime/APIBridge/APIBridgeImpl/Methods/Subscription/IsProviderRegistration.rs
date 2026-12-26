//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Subscription::IsProviderRegistration: Whether `method` is a provider-registration built-in
//!
//! ## Contract
//!
//! - Whether `method` is a provider-registration built-in.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Whether `method` is a provider-registration built-in.
	pub(in crate::Host::Runtime::APIBridge) fn IsProviderRegistration(
		method:&str,
	) -> bool {
		method.contains(".register")

			|| method.starts_with("window.create")

			|| method.starts_with("scm.create")

			|| method.starts_with("comments.create")

			|| method.starts_with("notebooks.create")

			|| method.starts_with("tests.create")

			|| method.starts_with("chat.create")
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
