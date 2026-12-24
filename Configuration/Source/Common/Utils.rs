//! # Common::Utils: utility functions for common operations
//!
//! ## Contract
//!
//! - Declares one `Fn` leaf per utility: `NowUnixTimestamp`,
//!   `NowUnixTimestampMS`, `NowUnixTimestampUS`, `GenerateID`,
//!   `SleepMilliseconds` and `SleepSeconds`.
//! - `MUST NOT` define a function in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod GenerateID;

pub mod NowUnixTimestamp;

pub mod NowUnixTimestampMS;

pub mod NowUnixTimestampUS;

pub mod SleepMilliseconds;

pub mod SleepSeconds;
