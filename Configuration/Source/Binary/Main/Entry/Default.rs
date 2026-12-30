//! # Binary::Main::Entry::Default: unit entry value
//!
//! ## Contract
//!
//! - `Default` builds the unit `Struct`.
//!
//! ## Limits
//!
//! - Stateless.

impl Default for Struct {

	fn default() -> Self { Self }
}

use super::Struct;
