//! # API::Utils: common VS Code API utilities
//!
//! ## Contract
//!
//! - Declares the utility children: `FromJSONValue`, `IsNull` and
//!   `ToJSONValue`.
//! - `MUST NOT` define a function in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod FromJSONValue;

pub mod IsNull;

pub mod ToJSONValue;
