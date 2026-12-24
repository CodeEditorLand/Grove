//! # Common::Test: the common utility tests
//!
//! ## Contract
//!
//! - Covers `Version::Const`, `Utils::NowUnixTimestamp::Fn` and
//!   `Utils::GenerateID::Fn`.
//! - Leaves: `TestVersion`, `TestNowUnixTimestamp`, `TestGenerateID`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Does not test the error or trait modules.

/// The version constant is a dotted version string.
mod TestVersion;

/// The Unix timestamp helper returns a positive time.
mod TestNowUnixTimestamp;

/// The ID generator returns distinct hyphenated IDs.
mod TestGenerateID;
