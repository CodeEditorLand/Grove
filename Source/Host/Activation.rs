//! Activation Module
//!
//! Handles extension activation events and orchestration.
//! Manages the activation lifecycle for extensions.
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
mod Tests;
