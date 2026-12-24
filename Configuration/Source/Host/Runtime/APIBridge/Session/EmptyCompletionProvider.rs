//! # Host::Runtime::APIBridge::Session::EmptyCompletionProvider: Placeholder completion provider used by the
//!
//! ## Contract
//!
//! - Placeholder completion provider used by the.
//!
//! ## Limits
//!
//! - See the item contract below for details.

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

pub mod CompletionItemProviderTrait;

/// Placeholder completion provider used by the
/// `languages.registerCompletionItemProvider` bridge built-in; the provider
/// object itself is not transported.
pub(in crate::Host::Runtime::APIBridge) struct Struct;
