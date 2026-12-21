//! # VSCode::ScmNamespace: the `scm` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `RegisterSourceControl(<Id>, <Label>) -> Disposable`: stores a
//!   registration under `"scm"` with `<Id>` as selector and `<Label>` as
//!   trigger text, forwards a `scm.createSourceControl` notification
//!   (`{extension_id, handle, id, label}`) when a transport is wired, and
//!   returns a `Disposable` that removes it and forwards
//!   `scm.disposeSourceControl` (`{extension_id, handle}`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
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
pub struct ScmNamespace {
	/// Active source-control registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,
}

impl Clone for ScmNamespace {
	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl ScmNamespace {
	/// Create a new ScmNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new ScmNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active source-control registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Register a source control with `Id` and `Label`; returns a `Disposable`
	/// that removes the registration and forwards the disposal.
	pub fn RegisterSourceControl(&self, Id:&str, Label:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"scm",
			Id,
			Label,
			"scm.createSourceControl",
			"scm.disposeSourceControl",
			"ScmNamespace",
			"registered source control",
			"disposed source control",
		)
	}
}

impl Default for ScmNamespace {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RegisterSourceControlStoresAndDisposes() {
		let Namespace = ScmNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Disposable = Namespace.RegisterSourceControl("git", "Git");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Disposable.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
