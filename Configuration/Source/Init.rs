//! # Library::Init: initialize the library
//!
//! ## Contract
//!
//! - `Fn() -> anyhow::Result<()>`: logs the version and returns `Ok(())`; it
//!   never fails.
//!
//! ## Limits
//!
//! - Does not configure logging or other global state despite its name; it
//!   only emits one `dev_log!` line.

use crate::Version::Const as Version;

/// Logs the Grove version and returns `Ok(())`.
///
/// The function performs no setup beyond one `dev_log!` line and never
/// returns an error.
pub fn Fn() -> anyhow::Result<()> {
	use crate::dev_log;

	dev_log!("grove", "Grove v{} initialized", Version);

	Ok(())
}
