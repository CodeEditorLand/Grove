//! # API::VSCode::CommandSurface::TestingNamespace::Methods::Registration::CreateTestController: Create a test controller (VS Code spelling)
//!
//! ## Contract
//!
//! - Create a test controller (VS Code spelling).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl CommandSurfaceTestingNamespace {
	/// Create a test controller (VS Code spelling).
	pub fn CreateTestController(&self, ID: &str, Label: &str) -> Disposable {
		self.RegisterTestController(ID, Label)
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
