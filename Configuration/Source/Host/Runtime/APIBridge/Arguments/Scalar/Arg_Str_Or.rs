//! # Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str_Or: Extract a string argument or return `Default`
//!
//! ## Contract
//!
//! - Extract a string argument or return `Default`.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract a string argument or return `Default`.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],

	Index:usize,

	Default:&str,
) -> String {

	Args.get(Index)
		.and_then(serde_json::Value::as_str)
		.map(String::from)
		.unwrap_or_else(|| Default.to_string())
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
