//! # VSCode::TestingNamespace: the `tests` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `RegisterTestController(<ID>, <Label>) -> Disposable`: stores a
//!   registration under `"tests"` with `<ID>` as selector and `<Label>` as
//!   trigger text, forwards a `tests.registerTestController` notification
//!   (`{extension_id, handle, id, label}`) when a transport is wired, and
//!   returns a `Disposable` that removes it and forwards
//!   `tests.unregisterTestController` (`{extension_id, handle}`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `CreateTestController(<ID>, <Label>) -> Disposable`: alias for
//!   `RegisterTestController` matching the VS Code name.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the controller object to Mountain, only the id and label
//!   strings; test items, runs and results are not forwarded.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track test state; it only forwards register/unregister.

use std::sync::Arc;

use serde_json;

use super::{Disposable::Disposable, ProviderStore::ProviderStore};
use crate::{Transport::Strategy::Transport, dev_log};

/// Testing namespace - the `vscode.tests` surface.
#[derive(Debug)]
pub struct TestingNamespace {
	/// Active test-controller registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,
}

impl Clone for TestingNamespace {
	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl TestingNamespace {
	/// Create a new TestingNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new TestingNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active test-controller registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Register a test controller with `ID` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards disposal.
	pub fn RegisterTestController(&self, ID:&str, Label:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"tests",
			ID,
			Label,
			"tests.registerTestController",
			"tests.unregisterTestController",
			"TestingNamespace",
			"registered test controller",
			"unregistered test controller",
		)
	}

	/// Create a test controller (VS Code spelling).
	pub fn CreateTestController(&self, ID:&str, Label:&str) -> Disposable {
		self.RegisterTestController(ID, Label)
	}
}

impl Default for TestingNamespace {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RegisterTestControllerStoresAndDisposes() {
		let Namespace = TestingNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Handle = Namespace.RegisterTestController("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Handle.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
