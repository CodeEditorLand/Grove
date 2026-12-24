//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Events::OnDidChangeTerminalShellIntegration: Subscribe to terminal shell-integration changes
//!
//! ## Contract
//!
//! - Subscribe to terminal shell-integration changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to terminal shell-integration changes.
	pub fn OnDidChangeTerminalShellIntegration(&self) -> Disposable {
		self.Subscribe("onDidChangeTerminalShellIntegration")
	}
}

use crate::API::VSCode::WindowSurface::TerminalNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
