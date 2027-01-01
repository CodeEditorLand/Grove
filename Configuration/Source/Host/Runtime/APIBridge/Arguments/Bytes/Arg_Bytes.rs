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

use anyhow::Result;

use base64::Engine;

use serde::{Deserialize, Serialize};

use tokio::sync::RwLock;

use crate::{
	API::{
		Types::{
			Completion::CompletionItem::CompletionCompletionItem as CompletionItem,
			Document::TextDocumentIdentifier::DocumentTextDocumentIdentifier as TextDocumentIdentifier,
			Geometry::Position::GeometryPosition as Position,
		},
		VSCode::{
			Contract::{
				Disposable::ContractDisposable as Disposable,
				DocumentSelector::ContractDocumentSelector as DocumentSelector,
			},
			ExtensionSurface::VSCodeAPI::ExtensionSurfaceVSCodeAPI as VSCodeAPI,
			LanguageSurface::CompletionItemProvider::{
				CompletionContext::CompletionItemProviderCompletionContext as CompletionContext,
				CompletionItemProvider::CompletionItemProviderCompletionItemProvider as CompletionItemProviderTrait,
			},
			WorkspaceSurface::Workspace::WorkspaceFolder::WorkspaceWorkspaceFolder as WorkspaceFolder,
		},
	},
	Host::Runtime::APIBridge::Arguments::Bytes::ParseBytes::Fn as ParseBytes,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		BridgeEventDispatcher as GuestEventDispatcher,
	},
	dev_log,
};
