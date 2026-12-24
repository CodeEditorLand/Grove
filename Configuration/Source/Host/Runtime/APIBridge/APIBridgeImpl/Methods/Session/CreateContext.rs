//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Session::CreateContext: Create an API context for an extension
//!
//! ## Contract
//!
//! - Create an API context for an extension.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Host::Runtime::APIBridge::APIBridgeImpl::Struct;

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

impl Struct {
	/// Create an API context for an extension
	pub async fn CreateContext(&self, extension_id:&str) -> Result<APIContext> {
		let context_id = format!("{}-{}", extension_id, uuid::Uuid::new_v4());

		let context = APIContext {
			active_editor:None,

			context_id:context_id.clone(),

			created_at:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),

			extension_id:extension_id.to_string(),

			selections:Vec::new(),

			workspace_folder:None,
		};

		let _ = self.contexts.insert(context_id.clone(), context.clone());

		// Update stats
		let mut Active = 0usize;

		let _ = self.contexts.scan::<String, ()>(.., |_, _| {
			Active += 1;

			std::ops::ControlFlow::Continue(())
		});

		let mut stats = self.stats.write().await;

		stats.active_contexts = Active;

		dev_log!(
			"extensions",
			"Created API context for extension: {}",
			extension_id
		);

		Ok(context)
	}
}
