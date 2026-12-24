//! # API::VSCode::CommandSurface::L10nNamespace::Methods::Construction::New: Create a new L10nNamespace instance (local only)
//!
//! ## Contract
//!
//! - Create a new L10nNamespace instance (local only).
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::CommandSurface::L10nNamespace::Struct;

use std::sync::{Arc, RwLock};

use crate::Transport::Strategy::Transport::Enum as Transport;

impl Struct {
	/// Create a new L10nNamespace instance (local only).
	pub fn new() -> Self {
		Self { bundle:Arc::new(RwLock::new(None)), transport:None }
	}
}
