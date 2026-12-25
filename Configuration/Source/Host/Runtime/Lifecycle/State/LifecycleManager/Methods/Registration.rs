//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Registration: handler registration
//!
//! ## Contract
//!
//! - Declares `RegisterCallback`, `RegisterExtension` and
//!   `UnregisterExtension`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod RegisterCallback;

pub mod RegisterExtension;

pub mod UnregisterExtension;
