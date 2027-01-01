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
pub struct ContractAPIStats {
	/// Total number of API calls
	pub total_calls: u64,

	/// Number of successful calls
	pub successful_calls: u64,

	/// Number of failed calls
	pub failed_calls: u64,

	/// Average latency in microseconds
	pub avg_latency_us: u64,

	/// Number of active contexts
	pub active_contexts: usize,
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
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
