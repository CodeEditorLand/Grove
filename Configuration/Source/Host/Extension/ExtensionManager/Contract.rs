//! # Host::Extension::ExtensionManager::Contract: extension records and states
//!
//! ## Contract
//!
//! - Declares `ExtensionInfo`, `ExtensionStats`, `ExtensionState` and
//!   `ExtensionType`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod ExtensionInfo;

pub mod ExtensionState;

pub mod ExtensionStats;

pub mod ExtensionType;
