//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Construction::WithAPI: Shared constructor over one facade
//!
//! ## Contract
//!
//! - Shared constructor over one facade.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl APIBridgeAPIBridgeImpl {
	/// Shared constructor over one facade.
	pub(in crate::Host::Runtime::APIBridge) fn WithAPI(
		api: Arc<VSCodeAPI>,
	) -> Self {
		let bridge = Self {
			api,

			api_methods: Arc::new(BBTreeMap::new()),

			contexts: Arc::new(BBTreeMap::new()),

			command_registrations: Arc::new(BBTreeMap::new()),

			event_dispatcher: Arc::new(std::sync::RwLock::new(None)),

			event_subscriptions: Arc::new(BBTreeMap::new()),

			handles: Arc::new(BBTreeMap::new()),

			provider_registrations: Arc::new(BBTreeMap::new()),

			stats: Arc::new(RwLock::new(APIStats::default())),

			telemetry_events: Arc::new(std::sync::Mutex::new(Vec::new())),

			text_editor_command_registrations: Arc::new(BBTreeMap::new()),
		};

		bridge.RegisterBuiltinMethods();

		bridge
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
	Host::Runtime::APIBridge::{
		APIBridgeImpl::APIBridgeAPIBridgeImpl,
		Contract::APIStats::ContractAPIStats as APIStats,
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		BridgeEventDispatcher as GuestEventDispatcher,
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
	},
	dev_log,
};
