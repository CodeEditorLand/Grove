//! # Host::Runtime::APIBridge::Arguments::Document::Arg_Selector: Parse a selector argument, defaulting to an empty selector
//!
//! ## Contract
//!
//! - Parse a selector argument, defaulting to an empty selector.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Parse a selector argument, defaulting to an empty selector.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],

	Index:usize,
) -> DocumentSelector {

	match Args.get(Index) {
		Some(Value) => {
			serde_json::from_value::<DocumentSelector>(Value.clone())
				.unwrap_or_default()
		},

		None => Vec::new(),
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
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
