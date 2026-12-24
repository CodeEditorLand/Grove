//! # Host::Runtime::Lifecycle::State::LifecycleManager::Contract: callback and handler types
//!
//! ## Contract
//!
//! - Declares `LifecycleCallback` and `LifecycleHandlerInfo`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod LifecycleCallback;

pub mod LifecycleHandlerInfo;
