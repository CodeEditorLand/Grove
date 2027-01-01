//! # Binary::Build::RuntimeBuild::Test: the runtime build tests
//!
//! ## Contract
//!
//! - Covers `RuntimeBuild::BuildRuntimeBuild::default` and
//!   `Struct::ValidateConfig`.
//! - Leaves: `TestRuntimeBuildDefault`, `TestValidateConfig`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Does not create a WASM runtime or a host.

/// The runtime build struct can be created.
mod TestRuntimeBuildDefault;

/// Validation accepts a default host config and refuses zero extensions.
mod TestValidateConfig;
