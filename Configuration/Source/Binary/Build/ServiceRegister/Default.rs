//! # Binary::Build::ServiceRegister::Default: unit register value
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
