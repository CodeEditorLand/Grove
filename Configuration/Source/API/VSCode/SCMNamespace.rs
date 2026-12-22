//! # VSCode::SCMNamespace: the `scm` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `RegisterSourceControl(<ID>, <Label>) -> Disposable`: stores a
//!   registration under `"scm"` with `<ID>` as selector and `<Label>` as
//!   trigger text, forwards a `scm.createSourceControl` notification
//!   (`{extension_id, handle, id, label}`) when a transport is wired, and
//!   returns a `Disposable` that removes it and forwards
//!   `scm.disposeSourceControl` (`{extension_id, handle}`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `InputBox(<ID>) -> Disposable`: creates a source-control input box and
//!   forwards its lifecycle notifications.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the source-control object to Mountain, only the id and label
//!   strings; resource groups, quick-diff providers and status-bar commands are
//!   not forwarded.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track source-control state; it only forwards create/dispose.

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport, dev_log};
use super::{Disposable::Disposable, ProviderStore::ProviderStore};

/// SCM namespace - the `vscode.scm` surface.
#[derive(Debug)]
pub struct SCMNamespace {
	/// Active source-control registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,
}

impl Clone for SCMNamespace {
	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl SCMNamespace {
	/// Create a new SCMNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new SCMNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active source-control registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Register a source control with `ID` and `Label`; returns a `Disposable`
	/// that removes the registration and forwards the disposal.
	pub fn RegisterSourceControl(&self, ID:&str, Label:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"scm",
			ID,
			Label,
			"scm.createSourceControl",
			"scm.disposeSourceControl",
			"ScmNamespace",
			"registered source control",
			"disposed source control",
		)
	}

	/// Create a source-control input box.
	pub fn InputBox(&self, ID:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"scmInputBox",
			ID,
			"",
			"scm.inputBox",
			"scm.disposeInputBox",
			"SCMNamespace",
			"created scm input box",
			"disposed scm input box",
		)
	}
}

impl Default for SCMNamespace {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RegisterSourceControlStoresAndDisposes() {
		let Namespace = SCMNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Handle = Namespace.RegisterSourceControl("git", "Git");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Handle.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
