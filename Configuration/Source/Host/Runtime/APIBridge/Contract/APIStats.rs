//! # Host::Runtime::APIBridge::Contract::APIStats: API statistics
//!
//! ## Contract
//!
//! - API statistics.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// API statistics
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Struct {

	/// Total number of API calls
	pub total_calls:u64,

	/// Number of successful calls
	pub successful_calls:u64,

	/// Number of failed calls
	pub failed_calls:u64,

	/// Average latency in microseconds
	pub avg_latency_us:u64,

	/// Number of active contexts
	pub active_contexts:usize,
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
