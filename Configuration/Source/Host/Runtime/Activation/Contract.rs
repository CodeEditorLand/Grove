//! # Host::Runtime::Activation::Contract: activation errors and results
//!
//! ## Contract
//!
//! - Declares the activation contract children: `ActivationError` and `Result`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod ActivationError;

pub mod Result;
