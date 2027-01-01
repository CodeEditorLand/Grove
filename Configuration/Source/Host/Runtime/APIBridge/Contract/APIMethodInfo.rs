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
pub struct ContractAPIMethodInfo {
	/// Method name. Built-ins borrow their name from the static dispatch
	/// table; dynamically registered methods own theirs.
	pub(in crate::Host::Runtime::APIBridge) name: Cow<'static, str>,

	/// Description. Borrowed for built-ins, owned for dynamic registrations.
	pub(in crate::Host::Runtime::APIBridge) description: Cow<'static, str>,

	/// Parameters schema (JSON Schema)
	pub(in crate::Host::Runtime::APIBridge) parameters:
		Option<serde_json::Value>,

	/// Return type schema (JSON Schema)
	pub(in crate::Host::Runtime::APIBridge) returns: Option<serde_json::Value>,

	/// Whether this method is async
	pub(in crate::Host::Runtime::APIBridge) is_async: bool,

	/// Call count
	pub(in crate::Host::Runtime::APIBridge) call_count: u64,

	/// Total execution time in microseconds
	pub(in crate::Host::Runtime::APIBridge) total_time_us: u64,

	/// Registered handler function
	pub(in crate::Host::Runtime::APIBridge) handler: Option<APIHandler>,

	/// Built-in dispatch name, if this method is backed by `DispatchBuiltin`.
	pub(in crate::Host::Runtime::APIBridge) builtin: Option<Cow<'static, str>>,
}

use std::{borrow::Cow, sync::Arc};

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
	Host::Runtime::APIBridge::Contract::APIHandler::ContractAPIHandler as APIHandler,
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
