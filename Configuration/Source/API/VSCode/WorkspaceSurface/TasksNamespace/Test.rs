//! # API::VSCode::WorkspaceSurface::TasksNamespace::Test: namespace tests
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
	fn RegisterTaskProviderStoresAndDisposes() {
		let Namespace = TasksNamespace::new();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);

		let Registration = Namespace.RegisterTaskProvider("npm");

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Registration.dispose();

		assert_eq!(Namespace.ActiveRegistrationCount(), 0);
	}

	#[test]
	fn ExecuteTaskWithoutTransportRefuses() {
		let Namespace = TasksNamespace::new();

		let Refused =
			Namespace.ExecuteTask(serde_json::json!({ "type": "npm" }));

		assert!(Refused.is_err());

		assert!(Refused.unwrap_err().contains("transport"));
	}

	use std::sync::{Arc, RwLock};

	use serde_json;

	use crate::{
		API::VSCode::{
			Contract::{
				Disposable::Struct as Disposable,
				ProviderStore::Struct as ProviderStore,
			},
			WorkspaceSurface::TasksNamespace::Struct as TasksNamespace,
		},
		Transport::Strategy::Transport::Enum as Transport,
		dev_log,
	};
}
