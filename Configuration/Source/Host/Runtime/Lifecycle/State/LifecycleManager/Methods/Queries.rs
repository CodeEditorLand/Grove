//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Queries: state and history reads
//!
//! ## Contract
//!
//! - Declares `GetEventHistory`, `GetEventHistoryForExtension`,
//!   `GetExtensionsInState`, `GetRegisteredExtensions` and `GetState`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod GetEventHistory;

pub mod GetEventHistoryForExtension;

pub mod GetExtensionsInState;

pub mod GetRegisteredExtensions;

pub mod GetState;
