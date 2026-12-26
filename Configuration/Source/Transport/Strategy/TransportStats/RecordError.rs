//! # Transport::Strategy::TransportStats::RecordError: record an error
//!
//! ## Contract
//!
//! - `Struct::RecordError(&mut self)`: increments the error counter.
//!
//! ## Limits
//!
//! - Counter only.

impl Struct {

	/// Record an error
	pub fn RecordError(&mut self) { self.errors += 1; }
}

use super::Struct;
