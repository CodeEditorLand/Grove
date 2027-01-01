//! # API::VSCodeAPIVersion: the current supported VS Code API version
//!
//! ## Contract
//!
//! - `Const: &str = "1.85.0"`: the current VS Code API version.
//!
//! ## Limits
//!
//! - A compile-time constant; it does not inspect the installed VS Code build.

/// VS Code API version compatibility
pub const Const: &str = "1.85.0";
