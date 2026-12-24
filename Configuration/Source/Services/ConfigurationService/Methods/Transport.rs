//! # Services::ConfigurationService::Methods::Transport: remote configuration
//!
//! ## Contract
//!
//! - Declares `GetAsync` and `SetAsync`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod GetAsync;

pub mod SetAsync;
