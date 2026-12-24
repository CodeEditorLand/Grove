//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Session: contexts and lifecycle
//!
//! ## Contract
//!
//! - Declares `CreateContext`, `GetBridgeCommands`, `GetContext`,
//!   `Invoke_Guest`, `RemoveContext`, `RemoveExtension`, `Stats` and
//!   `UpdateContext`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod CreateContext;

pub mod GetBridgeCommands;

pub mod GetContext;

pub mod Invoke_Guest;

pub mod RemoveContext;

pub mod RemoveExtension;

pub mod Stats;

pub mod UpdateContext;
