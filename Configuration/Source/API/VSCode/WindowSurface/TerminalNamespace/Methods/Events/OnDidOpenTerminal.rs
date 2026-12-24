//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Events::OnDidOpenTerminal: Subscribe to terminal opens
//!
//! ## Contract
//!
//! - Subscribe to terminal opens.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Subscribe to terminal opens.
	pub fn OnDidOpenTerminal(&self) -> Disposable {
		self.Subscribe("onDidOpenTerminal")
	}
}

use crate::API::VSCode::WindowSurface::TerminalNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};
use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
