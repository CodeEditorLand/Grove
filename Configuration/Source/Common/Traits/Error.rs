//! # Common::Traits::Error: trait-module error and result aliases
//!
//! ## Contract
//!
//! - `GroveError::Enum`: this module's `thiserror` error enum for the trait
//!   surface.
//! - `GroveResult::Type<<T>>`: alias for `Result<T, GroveError>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its item.

pub mod GroveError;

pub mod GroveResult;
