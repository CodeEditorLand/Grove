//! # API::VSCode::WindowSurface::TerminalNamespace::Methods::Events::OnDidCloseTerminal: Subscribe to terminal closes
//!
//! ## Contract
//!
//! - Subscribe to terminal closes.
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
	/// Subscribe to terminal closes.
	pub fn OnDidCloseTerminal(&self) -> Disposable {
		self.Subscribe("onDidCloseTerminal")
	}
}
