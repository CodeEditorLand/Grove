//! # VSCode::ExtensionSurface::Environment::Methods::Platform::GetEnvVar: Get an environment variable; `None` when unset or not valid Unicode
//!
//! ## Contract
//!
//! - Get an environment variable; `None` when unset or not valid Unicode.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {

	/// Get an environment variable; `None` when unset or not valid Unicode.
	pub fn GetEnvVar(&self, name:String) -> Option<String> {
		Hosted::Environment::Read::String(&name)
	}
}

use std::sync::Arc;

use serde_json;

use crate::{
	API::VSCode::ExtensionSurface::Environment::Struct,
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
