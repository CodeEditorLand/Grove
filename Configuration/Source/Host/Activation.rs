//! # Host::Activation: extension activation module
//!
//! ## What this is
//!
//! The module interface for extension activation events and orchestration:
//! context, engine, error, event, handler, record, report, result and wildcard
//! matcher children; it holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the activation engine
//!   owns lifecycle transitions and refusals.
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
