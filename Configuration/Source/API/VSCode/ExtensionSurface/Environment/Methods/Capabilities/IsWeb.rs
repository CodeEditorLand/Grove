//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities::IsWeb: Whether this host runs in a browser
//!
//! ## Contract
//!
//! - Whether this host runs in a browser.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::ExtensionSurface::Environment::Struct;

use std::sync::Arc;

use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Whether this host runs in a browser.
	pub fn IsWeb(&self) -> bool { self.UiKind() == "web" }
}
