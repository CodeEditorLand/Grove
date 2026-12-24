//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Events::OnDidChangeActiveTerminal: Subscribe to active-terminal changes
//!
//! ## Contract
//!
//! - Subscribe to active-terminal changes.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WindowSurface::TerminalNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Subscribe to active-terminal changes.
	pub fn OnDidChangeActiveTerminal(&self) -> Disposable {
		self.Subscribe("onDidChangeActiveTerminal")
	}
}
