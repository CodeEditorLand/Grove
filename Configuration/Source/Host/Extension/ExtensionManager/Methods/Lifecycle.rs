//! # Host::Extension::ExtensionManager::Methods::Lifecycle: load and state changes
//!
//! ## Contract
//!
//! - Declares `LoadExtension`, `RecordActivationTime`, `UnloadExtension` and
//!   `UpdateState`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod LoadExtension;

pub mod RecordActivationTime;

pub mod UnloadExtension;

pub mod UpdateState;
