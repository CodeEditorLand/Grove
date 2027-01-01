//! # API::MinVSCodeAPIVersion: the minimum supported VS Code API version
//!
//! ## Contract
//!
//! - `Const: &str = "1.80.0"`: the minimum supported VS Code API version.
//!
//! ## Limits
//!
//! - A compile-time constant; it does not inspect the installed VS Code build.

/// Minimum supported VS Code API version
pub const Const: &str = "1.80.0";
