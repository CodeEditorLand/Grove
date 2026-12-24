//! # DevLog::NowNano: the current timestamp
//!
//! ## Contract
//!
//! - `Fn() -> u64`: returns the current wall-clock time as nanoseconds since
//!   the Unix epoch (shared `Console::Telemetry::Emit::Timestamp::Fn`).
//!
//! ## Limits
//!
//! - Delegates to `Console::Telemetry::Emit::Timestamp::Fn`.

/// Returns the current wall-clock time as nanoseconds since the Unix epoch
/// (shared `Console::Telemetry::Emit::Timestamp::Fn`).
pub fn Fn() -> u64 { Console::Telemetry::Emit::Timestamp::Fn() }
