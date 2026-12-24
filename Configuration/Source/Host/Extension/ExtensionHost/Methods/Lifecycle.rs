//! # Host::Extension::ExtensionHost::Methods::Lifecycle: host lifecycle
//!
//! ## Contract
//!
//! - Declares `Activate`, `ActivateAll`, `Deactivate`, `DeactivateAll`,
//!   `LoadExtension`, `Shutdown` and `UnloadExtension`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Activate;

pub mod ActivateAll;

pub mod Deactivate;

pub mod DeactivateAll;

pub mod LoadExtension;

pub mod Shutdown;

pub mod UnloadExtension;
