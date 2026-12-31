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

		assert_eq!(Namespace.ActiveRegistrationCount(), 1);

		Namespace.RegisterTaskProvider("npm").dispose();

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
				Disposable::ContractDisposable as Disposable,
				ProviderStore::ContractProviderStore as ProviderStore,
			},
			WorkspaceSurface::TasksNamespace::WorkspaceSurfaceTasksNamespace as TasksNamespace,
		},
		Transport::Strategy::Transport::StrategyTransport as Transport,
		dev_log,
	};
}
