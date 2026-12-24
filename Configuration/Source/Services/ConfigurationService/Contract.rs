//! # Services::ConfigurationService::Contract: scope, value and watcher types
//!
//! ## Contract
//!
//! - Declares `ConfigurationScope`, `ConfigurationValue` and
//!   `ConfigurationWatcherCallback`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its item.

pub mod ConfigurationScope;

pub mod ConfigurationValue;

pub mod ConfigurationWatcherCallback;
