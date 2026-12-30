//! # Common::Utils::GenerateID: a unique identifier
//!
//! ## Contract
//!
//! - `Fn() -> String`: generates a unique ID string (timestamp + UUID v4).
//!
//! ## Limits
//!
//! - Uniqueness relies on UUID v4 and the millisecond timestamp.

/// Generates a unique ID string (timestamp + UUID v4).
pub fn Fn() -> String {

	format!(
		"{}-{}",

		super::NowUnixTimestampMS::Fn(),

		Hosted::Identity::UUID::Mint()
	)
}
