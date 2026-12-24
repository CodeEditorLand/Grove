//! # Host::Runtime::Activation::Engine: the activation engine and its inputs
//!
//! ## Contract
//!
//! - Declares the engine children: `ActivationContext`, `ActivationEngine`,
//!   `ActivationHandler` and `WildMatch`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod ActivationContext;

pub mod ActivationEngine;

pub(crate) mod ActivationHandler;

pub(crate) mod WildMatch;
