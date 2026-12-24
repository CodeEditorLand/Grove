//! # Host::Runtime::Activation: extension activation module
//!
//! ## Contract
//!
//! - Schema index: declares the categories `Contract` (`ActivationError`,
//!   `Result`), `Engine` (`ActivationContext`, `ActivationEngine`,
//!   `ActivationHandler`, `WildMatch`) and `Event` (`ActivationEvent`,
//!   `ActivationRecord`, `ActivationReport`) and the test module; holds no
//!   definition of its own.
//! - `MUST NOT` hold a definition at the index: each child has its own file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ActivationEngine` owns
//!   activation transitions and refusals.
//!
//! Schema index: this file declares its category children and holds no
//! definition of its own.

pub mod Contract;

pub mod Engine;

pub mod Event;

#[cfg(test)]
mod Test;
