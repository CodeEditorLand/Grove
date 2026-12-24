//! # VSCode::CommandSurface::DebugNamespace::Methods::Sessions::ActiveDebugSession: Get the active debug session
//!
//! ## Contract
//!
//! - Get the active debug session.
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
	/// Get the active debug session.
	pub async fn ActiveDebugSession(
		&self,
	) -> Result<Option<serde_json::Value>, String> {
		self.Request("debug:activeDebugSession", serde_json::json!({})).await
	}
}
