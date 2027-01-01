//! # API::MaxVSCodeAPIVersion: the maximum supported VS Code API version
//!
//! ## Contract
//!
//! - `Const: &str = "1.90.0"`: the maximum supported VS Code API version.
//!
//! ## Limits
//!
//! - A compile-time constant; it does not inspect the installed VS Code build.

/// Maximum supported VS Code API version
pub const Const: &str = "1.90.0";
