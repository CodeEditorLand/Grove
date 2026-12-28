//! # Host::Runtime::APIBridge::Arguments::Scalar::Arg_Str: Extract a string argument or fail naming the method
//!
//! ## Contract
//!
//! - Extract a string argument or fail naming the method.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract a string argument or fail naming the method.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],

	Index:usize,

	Method:&str,
) -> Result<String> {

	Args.get(Index)
		.and_then(serde_json::Value::as_str)
		.map(String::from)
		.ok_or_else(|| {
			anyhow::anyhow!("{} needs a string argument {}", Method, Index)
		})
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
