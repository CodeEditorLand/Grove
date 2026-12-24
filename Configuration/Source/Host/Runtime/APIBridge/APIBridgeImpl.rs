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
pub struct Struct {
	/// Registered API methods
	pub(in crate::Host::Runtime::APIBridge) api_methods:Arc<BBTreeMap<String, APIMethodInfo>>,

	/// API call statistics
	pub(in crate::Host::Runtime::APIBridge) stats:Arc<RwLock<APIStats>>,

	/// Active API contexts
	pub(in crate::Host::Runtime::APIBridge) contexts:Arc<BBTreeMap<String, APIContext>>,

	/// VS Code API facade the built-in methods call into
	pub(in crate::Host::Runtime::APIBridge) api:Arc<VSCodeAPI>,

	/// Live-guest event dispatcher, when a host wired one.
	pub(in crate::Host::Runtime::APIBridge) event_dispatcher:Arc<std::sync::RwLock<Option<Arc<GuestEventDispatcher>>>>,

	/// Extensions subscribed to host events, keyed by API event method.
	pub(in crate::Host::Runtime::APIBridge) event_subscriptions:Arc<BBTreeMap<String, Vec<String>>>,

	/// Extensions that registered a provider, keyed by `method:id`.
	pub(in crate::Host::Runtime::APIBridge) provider_registrations:Arc<BBTreeMap<String, String>>,

	/// Commands registered through the bridge, keyed by command id.
	pub(in crate::Host::Runtime::APIBridge) command_registrations:Arc<BBTreeMap<String, String>>,

	/// Text-editor commands registered through the bridge, keyed by command
	/// id.
	pub(in crate::Host::Runtime::APIBridge) text_editor_command_registrations:Arc<BBTreeMap<String, String>>,

	/// Live handles returned by create/register built-ins, keyed by handle.
	pub(in crate::Host::Runtime::APIBridge) handles:Arc<BBTreeMap<String, BridgeHandle>>,

	/// Telemetry entries recorded through `env.createTelemetryLogger` handles.
	pub(in crate::Host::Runtime::APIBridge) telemetry_events:Arc<std::sync::Mutex<Vec<serde_json::Value>>>,
}

use crate::Host::Runtime::APIBridge::Contract::APIMethodInfo::Struct as APIMethodInfo;
use crate::Host::Runtime::APIBridge::Session::BridgeHandle::Struct as BridgeHandle;
use crate::Host::Runtime::APIBridge::Contract::APIStats::Struct as APIStats;
use crate::Host::Runtime::APIBridge::Session::APIContext::Struct as APIContext;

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
	WASM::Bridge::EventDispatcher::{EventDispatchResult::Struct as EventDispatchResult, Struct as GuestEventDispatcher},
	dev_log,
};
