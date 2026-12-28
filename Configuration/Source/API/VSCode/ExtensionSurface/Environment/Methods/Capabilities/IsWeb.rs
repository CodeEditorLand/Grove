//! # VSCode::ExtensionSurface::Environment::Methods::Capabilities::IsWeb: Whether this host runs in a browser
//!
//! ## Contract
//!
//! - Whether this host runs in a browser.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Whether this host runs in a browser.
	pub fn IsWeb(&self) -> bool { self.UIKind() == "web" }
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
