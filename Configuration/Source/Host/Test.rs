//! # Host::Test: the host configuration tests
//!
//! ## Contract
//!
//! - Covers `HostConfig::default`, the `WithMaxExtensions`/`WithLazyActivation`
//!   builders and the shape of `ActivationResult`.
//! - Leaves: `TestHostConfigDefault`, `TestHostConfigBuilder`,
//!   `TestActivationResult`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - The tests do not exercise `ActivationConcurrency` clamping or the runtime.

/// The default host configuration enables 100 extensions and lazy activation.
mod TestHostConfigDefault;

/// The builders set the extension limit and lazy activation flag.
mod TestHostConfigBuilder;

/// The activation result carries its identity, contributes and success flag.
mod TestActivationResult;
