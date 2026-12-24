//! # VSCode::CommandSurface::DebugNamespace::Clone: clone shares the namespace state
//!
//! ## Contract
//!
//! - `Clone`: shares the namespace state across clones.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use std::sync::Arc;

use super::Struct;

impl Clone for Struct {
	fn clone(&self) -> Self {
		Self {
			breakpoints:Arc::clone(&self.breakpoints),

			store:Arc::clone(&self.store),

			transport:self.transport.clone(),
		}
	}
}
