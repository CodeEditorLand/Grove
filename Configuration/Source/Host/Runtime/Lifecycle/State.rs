//! # Host::Runtime::Lifecycle::State: lifecycle state and its manager
//!
//! ## Contract
//!
//! - Declares the lifecycle state children: `LifecycleState` and
//!   `LifecycleManager`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod LifecycleManager;

pub mod LifecycleState;
