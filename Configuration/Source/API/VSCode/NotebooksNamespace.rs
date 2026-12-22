//! # VSCode::NotebooksNamespace: the `notebooks` API surface
//!
//! ## Contract
//!
//! - `new() -> Self` / `NewWithTransport(<Transport>) -> Self`: build the
//!   namespace with an empty registration store and an optional transport.
//! - `RegisterNotebookSerializer(<ID>, <Label>) -> Disposable`: stores a
//!   registration under `"notebooks"` with `<ID>` as selector and `<Label>` as
//!   trigger text, forwards a `notebooks.registerNotebookSerializer`
//!   notification (`{extension_id, handle, id, label}`) when a transport is
//!   wired, and returns a `Disposable` that removes it and forwards
//!   `notebooks.disposeNotebookSerializer` (`{extension_id, handle}`).
//! - `ActiveRegistrationCount() -> usize`: number of stored registrations.
//! - `CreateNotebookController(<ID>, <Label>) -> Disposable`,
//!   `CreateRendererMessaging(<ID>) -> Disposable` and
//!   `RegisterNotebookCellStatusBarItemProvider(<ID>) -> Disposable`: register
//!   and forward their lifecycle notifications.
//! - `CreateNotebookControllerDetectionTask(<ID>) -> Disposable` and
//!   `RegisterKernelSourceActionProvider(<ID>) -> Disposable`: the same
//!   register/dispose lifecycle for newer notebook surfaces.
//! - `MUST NOT` block the caller on the transport: notification sends are
//!   spawned and never awaited (mechanism: `tokio::spawn`).
//!
//! ## Limits
//!
//! - Does not send the serializer object to Mountain, only the id and label
//!   strings; notebook document content, cells and renderers are not forwarded.
//! - Serialization failures for forwarded notifications are discarded.
//! - Does not track notebook state; it only forwards register/dispose.
//! - Controller detection tasks and kernel source action providers forward
//!   only their id; the provider objects are not serialized.

use std::sync::Arc;

use serde_json;

use super::{Disposable::Disposable, ProviderStore::ProviderStore};
use crate::{Transport::Strategy::Transport, dev_log};

/// Notebooks namespace - the `vscode.notebooks` surface.
#[derive(Debug)]
pub struct NotebooksNamespace {
	/// Active notebook-serializer registrations.
	store:Arc<ProviderStore>,

	/// Optional transport to Mountain for forwarding requests.
	transport:Option<Arc<Transport>>,
}

impl Clone for NotebooksNamespace {
	fn clone(&self) -> Self {
		Self { store:Arc::clone(&self.store), transport:self.transport.clone() }
	}
}

impl NotebooksNamespace {
	/// Create a new NotebooksNamespace instance (local storage only).
	pub fn new() -> Self {
		Self { store:Arc::new(ProviderStore::default()), transport:None }
	}

	/// Create a new NotebooksNamespace wired to a Mountain transport.
	pub fn NewWithTransport(transport:Arc<Transport>) -> Self {
		Self {
			store:Arc::new(ProviderStore::default()),

			transport:Some(transport),
		}
	}

	/// Returns the number of active notebook-serializer registrations.
	pub fn ActiveRegistrationCount(&self) -> usize { self.store.len() }

	/// Register a notebook serializer with `ID` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards the disposal.
	pub fn RegisterNotebookSerializer(
		&self,

		ID:&str,

		Label:&str,
	) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"notebooks",
			ID,
			Label,
			"notebooks.registerNotebookSerializer",
			"notebooks.disposeNotebookSerializer",
			"NotebooksNamespace",
			"registered notebook serializer",
			"disposed notebook serializer",
		)
	}

	/// Create a notebook controller.
	pub fn CreateNotebookController(&self, ID:&str, Label:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"notebookController",
			ID,
			Label,
			"notebooks.createNotebookController",
			"notebooks.disposeNotebookController",
			"NotebooksNamespace",
			"created notebook controller",
			"disposed notebook controller",
		)
	}

	/// Create renderer messaging for `ID`.
	pub fn CreateRendererMessaging(&self, ID:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"notebookRendererMessaging",
			ID,
			"",
			"notebooks.createRendererMessaging",
			"notebooks.disposeRendererMessaging",
			"NotebooksNamespace",
			"created notebook renderer messaging",
			"disposed notebook renderer messaging",
		)
	}

	/// Register a notebook cell status bar item provider.
	pub fn RegisterNotebookCellStatusBarItemProvider(
		&self,

		ID:&str,
	) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"notebookCellStatusBarItemProvider",
			ID,
			"",
			"notebooks.registerNotebookCellStatusBarItemProvider",
			"notebooks.unregisterNotebookCellStatusBarItemProvider",
			"NotebooksNamespace",
			"registered notebook cell status bar item provider",
			"unregistered notebook cell status bar item provider",
		)
	}

	/// Create a notebook controller detection task.
	pub fn CreateNotebookControllerDetectionTask(&self, ID:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"notebookControllerDetectionTask",
			ID,
			"",
			"notebooks.createNotebookControllerDetectionTask",
			"notebooks.disposeNotebookControllerDetectionTask",
			"NotebooksNamespace",
			"created notebook controller detection task",
			"disposed notebook controller detection task",
		)
	}

	/// Register a kernel source action provider.
	pub fn RegisterKernelSourceActionProvider(&self, ID:&str) -> Disposable {
		super::Registration::Register(
			&self.store,
			&self.transport,
			"notebookKernelSourceActionProvider",
			ID,
			"",
			"notebooks.registerKernelSourceActionProvider",
			"notebooks.unregisterKernelSourceActionProvider",
			"NotebooksNamespace",
			"registered kernel source action provider",
			"unregistered kernel source action provider",
		)
	}
}

impl Default for NotebooksNamespace {
	fn default() -> Self { Self::new() }
}

#[cfg(test)]
mod Test {
	use super::*;

	#[test]
	fn RegisterNotebookSerializerStoresAndDisposes() {
		let Namespace = NotebooksNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Handle = Namespace.RegisterNotebookSerializer("water", "Water");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Handle.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}
}
