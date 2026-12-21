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
