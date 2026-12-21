//! # VSCode::AuthenticationNamespace: the `authentication` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `RegisterAuthenticationProvider(<Id>, <Label>) -> Disposable`: stores a
//!   registration under `"authentication"` with `<Id>` as selector and
//!   `<Label>` as trigger text, forwards an
//!   `authentication.registerAuthenticationProvider` notification
//!   (`{extension_id, handle, id, label}`) when a transport is wired, and
//!   returns a `Disposable` that removes it and forwards
//!   `authentication.unregisterAuthenticationProvider` (`{extension_id,
//!   handle}`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the provider object or session scopes to Mountain, only the
//!   id and label strings; sign-in prompts and token storage are not forwarded.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track authentication state; it only forwards register/unregister.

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

	/// Register an authentication provider with `Id` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards disposal.
	pub fn RegisterAuthenticationProvider(
		&self,

		Id:&str,

		Label:&str,
	) -> Disposable {
		let Handle =
			self.store.insert_with_trigger("authentication", Id, Label);

		dev_log!(
			"extensions",
			"[AuthenticationNamespace] registered authentication provider handle={} id={}",
			Handle,
			Id
		);

		if let Some(Transport) = &self.transport {
			let Notification = serde_json::json!({
				"method": "authentication.registerAuthenticationProvider",
				"parameters": {
					"extension_id": "grove-extension",
					"handle": Handle,
					"id": Id,
					"label": Label,
				}
			});

			if let Ok(Bytes) = serde_json::to_vec(&Notification) {
				let TransportClone = Arc::clone(Transport);

				if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
					Runtime.spawn(async move {
						let _ = TransportClone.SendNoResponse(&Bytes).await;
					});
				}
			}
		}

		let Store = Arc::clone(&self.store);

		let TransportForDispose = self.transport.as_ref().map(Arc::clone);

		Disposable::WithCallback(Box::new(move || {
			Store.remove(Handle);

			dev_log!(
				"extensions",
				"[AuthenticationNamespace] unregistered authentication provider handle={}",
				Handle
			);

			if let Some(Transport) = &TransportForDispose {
				let Notification = serde_json::json!({
					"method": "authentication.unregisterAuthenticationProvider",
					"parameters": {
						"extension_id": "grove-extension",
						"handle": Handle,
					}
				});

				if let Ok(Bytes) = serde_json::to_vec(&Notification) {
					let TransportClone = Arc::clone(Transport);

					if let Ok(Runtime) = tokio::runtime::Handle::try_current() {
						Runtime.spawn(async move {
							let _ = TransportClone.SendNoResponse(&Bytes).await;
						});
					}
				}
			}
		}))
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

		let Disposable =
			Namespace.RegisterAuthenticationProvider("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Disposable.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
