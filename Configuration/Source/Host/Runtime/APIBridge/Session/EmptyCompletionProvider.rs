//! # Host::Runtime::APIBridge::Session::EmptyCompletionProvider: placeholder completion provider used by the `languages.registerCompletionItemProvider` bridge built-in; the provider object itself is not transported
//!
//! ## Contract
//!
//! - placeholder completion provider used by the
//!   `languages.registerCompletionItemProvider` bridge built-in; the provider
//!   object itself is not transported.
//!
//! ## Limits
//!
//! - See the item contract below for details.

pub mod CompletionItemProviderTrait;

/// Placeholder completion provider used by the
/// `languages.registerCompletionItemProvider` bridge built-in; the provider
/// object itself is not transported.
pub(in crate::Host::Runtime::APIBridge) struct SessionEmptyCompletionProvider;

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
			LanguageSurface::CompletionItemProvider::CompletionContext::CompletionItemProviderCompletionContext as CompletionContext,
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
