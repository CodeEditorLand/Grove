//! # VSCode::LmNamespace: the `lm` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `RegisterChatModelProvider(<ID>, <Label>) -> Disposable`: stores a
//!   registration under `"lm"` with `<ID>` as selector and `<Label>` as trigger
//!   text, forwards a `lm.registerLanguageModelChatProvider` notification
//!   (`{extension_id, handle, id, label}`) when a transport is wired, and
//!   returns a `Disposable` that removes it and forwards
//!   `lm.unregisterLanguageModelChatProvider` (`{extension_id, handle}`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `SelectChatModels(<Selector>) -> Result<Vec<Value>, String>`, `Tools() ->
//!   Result<Vec<Value>, String>` and `InvokeTool(<Name>, <Input>) ->
//!   Result<Value, String>`: round-trip the matching `lm:*` request; refuse
//!   without a transport.
//! - `OnDidChangeChatModels() -> Disposable`, `RegisterTool(<Name>) ->
//!   Disposable` and `RegisterMcpServerDefinitionProvider(<ID>) -> Disposable`:
//!   register and forward their lifecycle notifications.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the provider object to Mountain, only the id and label
//!   strings; chat model selection, response streaming and token counts are not
//!   forwarded.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track model state; it only forwards register/unregister.

use std::sync::Arc;

use serde_json;

use super::{Disposable::Disposable, ProviderStore::ProviderStore};
use crate::{Transport::Strategy::Transport, dev_log};

/// Language-model namespace - the `vscode.lm` surface.
#[derive(Debug)]
pub struct LmNamespace {
	/// Active language-model provider registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,
}

impl Clone for LmNamespace {
	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl LmNamespace {
	/// Create a new LmNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new LmNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active language-model provider registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Register a language-model chat provider with `ID` and `Label`; returns
	/// a `Disposable` that removes the registration and forwards disposal.
	pub fn RegisterChatModelProvider(&self, ID:&str, Label:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"lm",
			ID,
			Label,
			"lm.registerLanguageModelChatProvider",
			"lm.unregisterLanguageModelChatProvider",
			"LmNamespace",
			"registered chat model provider",
			"unregistered chat model provider",
		)
	}

	/// Send one `lm:*` request and parse its JSON reply.
	async fn Request(
		&self,

		Method:&str,

		Parameters:serde_json::Value,
	) -> Result<serde_json::Value, String> {
		let Some(Transport) = &self.transport else {
			return Err(format!("{} requires a transport", Method));
		};

		let Message = serde_json::json!({
			"method": Method,
			"parameters": Parameters,
		});

		let Bytes = serde_json::to_vec(&Message)
			.map_err(|e| format!("{} serialise: {}", Method, e))?;

		let Response = Transport
			.send(&Bytes)
			.await
			.map_err(|e| format!("{} send: {}", Method, e))?;

		serde_json::from_slice(&Response)
			.map_err(|e| format!("{} parse: {}", Method, e))
	}

	/// Select chat models matching `Selector`.
	pub async fn SelectChatModels(
		&self,

		Selector:serde_json::Value,
	) -> Result<Vec<serde_json::Value>, String> {
		match self
			.Request(
				"lm:selectChatModels",
				serde_json::json!({ "selector": Selector }),
			)
			.await?
		{
			serde_json::Value::Array(Items) => Ok(Items),

			serde_json::Value::Object(Object) => {
				Ok(Object
					.get("models")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			_ => Ok(Vec::new()),
		}
	}

	/// List the available language-model tools.
	pub async fn Tools(&self) -> Result<Vec<serde_json::Value>, String> {
		match self.Request("lm:tools", serde_json::json!({})).await? {
			serde_json::Value::Array(Items) => Ok(Items),

			serde_json::Value::Object(Object) => {
				Ok(Object
					.get("tools")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			_ => Ok(Vec::new()),
		}
	}

	/// Invoke a language-model tool.
	pub async fn InvokeTool(
		&self,

		Name:&str,

		Input:serde_json::Value,
	) -> Result<serde_json::Value, String> {
		self.Request(
			"lm:invokeTool",
			serde_json::json!({ "input": Input, "name": Name }),
		)
		.await
	}

	/// Subscribe to chat-model changes.
	pub fn OnDidChangeChatModels(&self) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"lmEvent",
			"onDidChangeChatModels",
			"",
			"lm.onDidChangeChatModels",
			"lm.unregisterOnDidChangeChatModels",
			"LmNamespace",
			"subscribed to chat model changes",
			"unsubscribed from chat model changes",
		)
	}

	/// Register a language-model tool.
	pub fn RegisterTool(&self, Name:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"lmTool",
			Name,
			"",
			"lm.registerTool",
			"lm.unregisterTool",
			"LmNamespace",
			"registered language model tool",
			"unregistered language model tool",
		)
	}

	/// Register an MCP server definition provider.
	pub fn RegisterMcpServerDefinitionProvider(&self, ID:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"lmMcpProvider",
			ID,
			"",
			"lm.registerMcpServerDefinitionProvider",
			"lm.unregisterMcpServerDefinitionProvider",
			"LmNamespace",
			"registered mcp server definition provider",
			"unregistered mcp server definition provider",
		)
	}
}

impl Default for LmNamespace {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RegisterChatModelProviderStoresAndDisposes() {
		let Namespace = LmNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Handle = Namespace.RegisterChatModelProvider("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Handle.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
