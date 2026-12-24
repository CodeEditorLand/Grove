//! # Host::Runtime::Activation::Event: activation events, records and reports
//!
//! ## Contract
//!
//! - Declares the event children: `ActivationEvent`, `ActivationRecord` and
//!   `ActivationReport`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod ActivationEvent;

pub mod ActivationRecord;

pub mod ActivationReport;
