//! # Host::Runtime::APIBridge::Contract::APIMethodInfo: API method registration
//!
//! ## Contract
//!
//! - API method registration.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// API method registration
pub struct Struct {

	/// Method name
	pub(in crate::Host::Runtime::APIBridge) name:String,

	/// Description
	pub(in crate::Host::Runtime::APIBridge) description:String,

	/// Parameters schema (JSON Schema)
	pub(in crate::Host::Runtime::APIBridge) parameters:
		Option<serde_json::Value>,

	/// Return type schema (JSON Schema)
	pub(in crate::Host::Runtime::APIBridge) returns:Option<serde_json::Value>,

	/// Whether this method is async
	pub(in crate::Host::Runtime::APIBridge) is_async:bool,

	/// Call count
	pub(in crate::Host::Runtime::APIBridge) call_count:u64,

	/// Total execution time in microseconds
	pub(in crate::Host::Runtime::APIBridge) total_time_us:u64,

	/// Registered handler function
	pub(in crate::Host::Runtime::APIBridge) handler:Option<APIHandler>,

	/// Built-in dispatch name, if this method is backed by `DispatchBuiltin`.
	pub(in crate::Host::Runtime::APIBridge) builtin:Option<String>,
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
	Host::Runtime::APIBridge::Contract::APIHandler::Type as APIHandler,
	Transport::Strategy::Transport::Enum as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::Struct as EventDispatchResult,
		Struct as GuestEventDispatcher,
	},
	dev_log,
};
