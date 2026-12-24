//! # Services::ConfigurationService::Methods::Watchers: watcher registration
//!
//! ## Contract
//!
//! - Declares `NotifyWatchers`, `RegisterWatcher` and `UnregisterWatcher`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod NotifyWatchers;

pub mod RegisterWatcher;

pub mod UnregisterWatcher;
