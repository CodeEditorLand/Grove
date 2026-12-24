//! # VSCode::CommandSurface::DebugNamespace::Methods::Sessions::ActiveDebugConsole: Get the active debug console
//!
//! ## Contract
//!
//! - Get the active debug console.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::CommandSurface::DebugNamespace::Struct;

use std::sync::{Arc, RwLock};

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};
use crate::API::VSCode::Contract::{Disposable::Struct as Disposable, ProviderStore::Struct as ProviderStore};

impl Struct {
	/// Get the active debug console.
	pub async fn ActiveDebugConsole(
		&self,
	) -> Result<Option<serde_json::Value>, String> {
		self.Request("debug:activeDebugConsole", serde_json::json!({})).await
	}
}
