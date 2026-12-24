//! # Binary::Main::Entry::Default: unit entry value
//!
//! ## Contract
//!
//! - `Default` builds the unit `Struct`.
//!
//! ## Limits
//!
//! - Stateless.

use super::Struct;

impl Default for Struct {
	fn default() -> Self { Self }
}
