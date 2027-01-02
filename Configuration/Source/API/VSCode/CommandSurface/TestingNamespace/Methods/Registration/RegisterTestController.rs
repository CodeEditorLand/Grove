//! # API::VSCode::CommandSurface::TestingNamespace::Methods::Registration::RegisterTestController: register a test controller with `ID` and `Label`; returns a `Disposable` that removes the registration and forwards disposal
//!
//! ## Contract
//!
//! - register a test controller with `ID` and `Label`; returns a `Disposable`
//!   that removes the registration and forwards disposal.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceTestingNamespace {
	/// Register a test controller with `ID` and `Label`; returns a
	/// `Disposable` that removes the registration and forwards disposal.
	pub fn RegisterTestController(&self, ID: &str, Label: &str) -> Disposable {
		crate::API::VSCode::Contract::Registration::Register::Fn(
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
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::{
		CommandSurface::TestingNamespace::CommandSurfaceTestingNamespace,
		Contract::{
			Disposable::ContractDisposable as Disposable,
			ProviderStore::ContractProviderStore as ProviderStore,
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
