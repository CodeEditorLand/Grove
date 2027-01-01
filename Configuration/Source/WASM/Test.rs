//! # WASM::Test: the WASM runtime default tests
//!
//! ## Contract
//!
//! - Covers `WASMConfig::default` against `Limit::DefaultMemoryLimitMB::Const`
//!   and `WASMStats::WASMWASMStats::default`.
//! - Leaves: `TestDefaultConfig`, `TestStatsDefault`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Does not instantiate a runtime or load a module.

/// The default config carries the default memory limit.
mod TestDefaultConfig;

/// Default stats start with zero modules and instances.
mod TestStatsDefault;
