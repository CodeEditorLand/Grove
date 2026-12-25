//! # API::VSCode::WorkspaceSurface::NotebooksNamespace::Test: namespace tests
//!
//! ## Contract
//!
//! - namespace tests.
//!
//! ## Limits
//!
//! - See the item contract below for details.

#[cfg(test)]
mod Test {
	#[test]
	fn RegisterNotebookSerializerStoresAndDisposes() {
		let Namespace = NotebooksNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Namespace.RegisterNotebookSerializer("water", "Water").dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}

	use std::sync::Arc;

	use serde_json;

	use crate::{
		API::VSCode::{
			Contract::{
				Disposable::Struct as Disposable,
				ProviderStore::Struct as ProviderStore,
			},
			WorkspaceSurface::NotebooksNamespace::Struct as NotebooksNamespace,
		},
		Transport::Strategy::Transport::Enum as Transport,
		dev_log,
	};
}
