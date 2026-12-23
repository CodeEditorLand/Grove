//! # VSCode::AuthenticationNamespace: the `authentication` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `RegisterAuthenticationProvider(<ID>, <Label>) -> Disposable`: stores a
//!   registration under `"authentication"` with `<ID>` as selector and
//!   `<Label>` as trigger text, forwards an
//!   `authentication.registerAuthenticationProvider` notification
//!   (`{extension_id, handle, id, label}`) when a transport is wired, and
//!   returns a `Disposable` that removes it and forwards
//!   `authentication.unregisterAuthenticationProvider` (`{extension_id,
//!   handle}`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `GetSession(<ProviderID>, <Scopes>) -> Result<Option<Value>, String>`:
//!   round-trip `authentication:getSession`; refuses without a transport.
//! - `GetAccounts(<ProviderID>) -> Result<Vec<Value>, String>`: round-trip
//!   `authentication:getAccounts`; refuses without a transport.
//! - `OnDidChangeSessions(<ProviderID>) -> Disposable`: register an event
//!   subscription and forward its lifecycle notifications.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the provider object or session scopes to Mountain, only the
//!   id and label strings; sign-in prompts and token storage are not forwarded.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track authentication state; it only forwards register/unregister.
//! - `GetAccounts` treats `null` as an empty account list and returns an
//!   explicit error for any other non-array/non-object reply.

use std::sync::Arc;

use serde_json;

use super::{Disposable::Disposable, ProviderStore::ProviderStore};
use crate::{Transport::Strategy::Transport, dev_log};

/// Authentication namespace - the `vscode.authentication` surface.
#[derive(Debug)]
pub struct AuthenticationNamespace {
	/// Active authentication-provider registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,
}

impl Clone for AuthenticationNamespace {
	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl AuthenticationNamespace {
	/// Create a new AuthenticationNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new AuthenticationNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active authentication-provider registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Register an authentication provider with `ID` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards disposal.
	pub fn RegisterAuthenticationProvider(
		&self,

		ID:&str,

		Label:&str,
	) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"authentication",
			ID,
			Label,
			"authentication.registerAuthenticationProvider",
			"authentication.unregisterAuthenticationProvider",
			"AuthenticationNamespace",
			"registered authentication provider",
			"unregistered authentication provider",
		)
	}

	/// Send one `authentication:*` request and parse its JSON reply.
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

	/// Get a session for `ProviderID` and `Scopes`.
	pub async fn GetSession(
		&self,

		ProviderID:&str,

		Scopes:Vec<String>,
	) -> Result<Option<serde_json::Value>, String> {
		match self
			.Request(
				"authentication:getSession",
				serde_json::json!({
					"providerId": ProviderID,
					"scopes": Scopes,
				}),
			)
			.await?
		{
			serde_json::Value::Null => Ok(None),

			Value => Ok(Some(Value)),
		}
	}

	/// Get the accounts known for `ProviderID`.
	pub async fn GetAccounts(
		&self,

		ProviderID:&str,
	) -> Result<Vec<serde_json::Value>, String> {
		match self
			.Request(
				"authentication:getAccounts",
				serde_json::json!({ "providerId": ProviderID }),
			)
			.await?
		{
			serde_json::Value::Array(Items) => Ok(Items),

			serde_json::Value::Object(Object) => {
				Ok(Object
					.get("accounts")
					.and_then(serde_json::Value::as_array)
					.cloned()
					.unwrap_or_default())
			},

			serde_json::Value::Null => Ok(Vec::new()),

			Other => {
				Err(format!(
					"authentication:getAccounts: unexpected reply shape {}",
					Other
				))
			},
		}
	}

	/// Subscribe to session changes for `ProviderID`.
	pub fn OnDidChangeSessions(&self, ProviderID:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"authenticationEvent",
			ProviderID,
			"",
			"authentication.onDidChangeSessions",
			"authentication.unregisterOnDidChangeSessions",
			"AuthenticationNamespace",
			"subscribed to authentication session changes",
			"unsubscribed from authentication session changes",
		)
	}
}

impl Default for AuthenticationNamespace {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RegisterAuthenticationProviderStoresAndDisposes() {
		let Namespace = AuthenticationNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Handle = Namespace.RegisterAuthenticationProvider("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Handle.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
