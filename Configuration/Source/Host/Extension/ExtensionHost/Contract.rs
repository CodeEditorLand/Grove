//! # Host::Extension::ExtensionHost::Contract: host state and stats
//!
//! ## Contract
//!
//! - Declares `HostState` and `HostStats`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod HostState;

pub mod HostStats;
