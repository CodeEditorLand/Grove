//! # Host::Runtime::Activation::Event::ActivationReport::IsComplete: completion test
//!
//! ## Contract
//!
//! - `Struct::IsComplete(&self) -> bool`: true when `failed` is empty.
//!
//! ## Limits
//!
//! - An empty report counts as complete.

use super::Struct;

impl Struct {
	/// Whether every attempted extension activated
	pub fn IsComplete(&self) -> bool { self.failed.is_empty() }
}
