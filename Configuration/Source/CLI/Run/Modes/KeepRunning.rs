//! # CLI::Run::Modes::KeepRunning: keep the process running until Ctrl+C
//!
//! ## Contract
//!
//! - `Fn()`: awaits the Ctrl+C signal; a listener failure is logged and
//!   swallowed.
//!
//! ## Limits
//!
//! - Waits only for Ctrl+C; no other shutdown signal is observed.

/// Keep the process running until Ctrl+C.
pub(in crate::CLI::Run) async fn Fn() {

	if let Err(error) = tokio::signal::ctrl_c().await {
		dev_log!(
			"lifecycle",

			"Failed to listen for the shutdown signal: {}",

			error
		);
	}
}

use crate::dev_log;
