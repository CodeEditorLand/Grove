//! # Main::MainResult: the binary's result type
//!
//! ## What this is
//!
//! The alias the standalone Grove binary returns from its entry point.
//!
//! ## What it refuses
//!
//! - A swallowed failure: it is `anyhow::Result`, so the binary's entry cannot
//!   report success while carrying an error it never printed.

/// Main entry result
pub type MainResult<T> = anyhow::Result<T>;
