//! # Host::Activation: extension activation module
//!
//! ## Contract
//!
//! - Schema index: declares `ActivationContext`, `ActivationEngine`,
//!   `ActivationError`, `ActivationEvent`, `ActivationHandler`,
//!   `ActivationRecord`, `ActivationReport`, `Result`, `WildMatch` and the test
//!   module; holds no definition of its own.
//! - `MUST NOT` hold a definition at the index: each child has its own file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ActivationEngine` owns
//!   activation transitions and refusals.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ActivationContext;

pub mod ActivationEngine;

pub mod ActivationError;

pub mod ActivationEvent;

pub(crate) mod ActivationHandler;

pub mod ActivationRecord;

pub mod ActivationReport;

pub mod Result;

pub(crate) mod WildMatch;

#[cfg(test)]
mod Test;
