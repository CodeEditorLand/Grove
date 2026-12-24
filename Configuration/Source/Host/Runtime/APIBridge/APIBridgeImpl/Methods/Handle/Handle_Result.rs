//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Handle::Handle_Result: Retain a create/register result and build its JSON handle object
//!
//! ## Contract
//!
//! - Retain a create/register result and build its JSON handle object.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Host::Runtime::APIBridge::APIBridgeImpl::Struct;

use crate::Host::Runtime::APIBridge::Arguments::Provider::Handle_Methods::Fn as Handle_Methods;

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
	/// Retain a create/register result and build its JSON handle object.
	///
	/// The returned object carries the original `id`, a unique `handle`,
	/// the creating `method`, `dispose: true` and any extra fields the
	/// built-in exposes. Both `method:id` and `method:handle` are recorded for
	/// provider callback routing.
	pub(in crate::Host::Runtime::APIBridge) fn Handle_Result(
		&self,

		extension_id:&str,

		method:&str,

		id:&str,

		disposable:Disposable,

		extra:serde_json::Value,
	) -> serde_json::Value {
		let Handle = self.RetainHandle(
			extension_id,
			method,
			id,
			disposable,
			extra.clone(),
		);

		self.RecordProviderRegistration(extension_id, method, id);

		self.RecordProviderRegistration(extension_id, method, &Handle);

		let mut Object = match extra {
			serde_json::Value::Object(Object) => Object,

			_ => serde_json::Map::new(),
		};

		let _ = Object.insert("dispose".to_string(), serde_json::json!(true));

		let _ = Object.insert("handle".to_string(), serde_json::json!(Handle));

		let _ = Object.insert("id".to_string(), serde_json::json!(id));

		let _ = Object.insert("method".to_string(), serde_json::json!(method));

		let Methods = Handle_Methods(method);

		if Methods.as_object().is_some_and(|Map| !Map.is_empty()) {
			let _ = Object.insert("methods".to_string(), Methods);
		}

		serde_json::Value::Object(Object)
	}
}
