//! # Host::Runtime::APIBridge::Arguments::Bytes::Arg_Bytes: Extract a byte argument: an array of bytes, a base64 string or an object
//!
//! ## Contract
//!
//! - Extract a byte argument: an array of bytes, a base64 string or an object.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Extract a byte argument: an array of bytes, a base64 string or an object
/// with `base64`/`bytes`/`data`/`content`.
pub(in crate::Host::Runtime::APIBridge) fn Fn(
	Args:&[serde_json::Value],

	Index:usize,

	Method:&str,
) -> Result<Vec<u8>> {

	let Some(Value) = Args.get(Index) else {
		return Err(anyhow::anyhow!(
			"{} needs a byte argument {}",

			Method,

			Index
		));
	};

	ParseBytes(Value, Method)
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
	Host::Runtime::APIBridge::Arguments::Bytes::ParseBytes::Fn as ParseBytes,
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
