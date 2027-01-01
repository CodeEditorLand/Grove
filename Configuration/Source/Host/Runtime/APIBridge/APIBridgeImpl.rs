//! # Host::Runtime::APIBridge::APIBridgeImpl: VS Code API bridge for Grove
//!
//! ## Contract
//!
//! - VS Code API bridge for Grove.
//!
//! ## Limits
//!
//! - See the item contract below for details.

pub mod Default;

pub mod Methods;

/// VS Code API bridge for Grove
pub struct APIBridgeAPIBridgeImpl {

	/// Registered API methods
	pub(in crate::Host::Runtime::APIBridge) api_methods:
		Arc<BBTreeMap<String, APIMethodInfo>>,

	/// API call statistics
	pub(in crate::Host::Runtime::APIBridge) stats:Arc<RwLock<APIStats>>,

	/// Active API contexts
	pub(in crate::Host::Runtime::APIBridge) contexts:
		Arc<BBTreeMap<String, APIContext>>,

	/// VS Code API facade the built-in methods call into
	pub(in crate::Host::Runtime::APIBridge) api:Arc<VSCodeAPI>,

	/// Live-guest event dispatcher, when a host wired one.
	pub(in crate::Host::Runtime::APIBridge) event_dispatcher:
		Arc<std::sync::RwLock<Option<Arc<GuestEventDispatcher>>>>,

	/// Extensions subscribed to host events, keyed by API event method.
	pub(in crate::Host::Runtime::APIBridge) event_subscriptions:
		Arc<BBTreeMap<String, Vec<String>>>,

	/// Extensions that registered a provider, keyed by `method:id`; each key
	/// holds the de-duplicated, registration-ordered owner list (most recent
	/// last) so one extension's registration or disposal never removes
	/// another's routing entry.
	pub(in crate::Host::Runtime::APIBridge) provider_registrations:
		Arc<BBTreeMap<String, Vec<String>>>,

	/// Commands registered through the bridge, keyed by command id; each key
	/// holds the de-duplicated, registration-ordered owner list (most recent
	/// last) so one extension's disposal or deactivation never removes another
	/// owner's command.
	pub(in crate::Host::Runtime::APIBridge) command_registrations:
		Arc<BBTreeMap<String, Vec<String>>>,

	/// Text-editor commands registered through the bridge, keyed by command
	/// id, with the same ordered owner list as `command_registrations`.
	pub(in crate::Host::Runtime::APIBridge) text_editor_command_registrations:
		Arc<BBTreeMap<String, Vec<String>>>,

	/// Live handles returned by create/register built-ins, keyed by handle.
	pub(in crate::Host::Runtime::APIBridge) handles:
		Arc<BBTreeMap<String, BridgeHandle>>,

	/// Telemetry entries recorded through `env.createTelemetryLogger` handles.
	pub(in crate::Host::Runtime::APIBridge) telemetry_events:
		Arc<std::sync::Mutex<Vec<serde_json::Value>>>,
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
		Contract::{
			APIMethodInfo::ContractAPIMethodInfo as APIMethodInfo,
			APIStats::ContractAPIStats as APIStats,
		},
		Session::{
			APIContext::SessionAPIContext as APIContext,
			BridgeHandle::SessionBridgeHandle as BridgeHandle,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	WASM::Bridge::EventDispatcher::{
		EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
		BridgeEventDispatcher as GuestEventDispatcher,
	},
	dev_log,
};
