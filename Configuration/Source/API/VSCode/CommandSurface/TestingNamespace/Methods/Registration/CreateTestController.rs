//! # API::VSCode::CommandSurface::TestingNamespace::Methods::Registration::CreateTestController: Create a test controller (VS Code spelling)
//!
//! ## Contract
//!
//! - Create a test controller (VS Code spelling).
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Create a test controller (VS Code spelling).
	pub fn CreateTestController(&self, ID:&str, Label:&str) -> Disposable {
		self.RegisterTestController(ID, Label)
	}
}

use crate::API::VSCode::CommandSurface::TestingNamespace::Struct;

use std::sync::Arc;

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
