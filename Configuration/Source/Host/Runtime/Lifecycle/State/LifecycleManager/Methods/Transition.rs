//! # Host::Runtime::Lifecycle::State::LifecycleManager::Methods::Transition: transition engine
//!
//! ## Contract
//!
//! - Declares `DetermineNextState`, `PerformStateTransition`, `TriggerEvent`
//!   and `transition`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod DetermineNextState;

pub mod PerformStateTransition;

pub mod TriggerEvent;

pub mod Transition;
