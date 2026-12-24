//! # Host::Runtime::Lifecycle::Event: lifecycle events and their records
//!
//! ## Contract
//!
//! - Declares the lifecycle event children: `LifecycleEvent`,
//!   `LifecycleEventHandler` and `LifecycleEventRecord`.
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod LifecycleEvent;

pub mod LifecycleEventRecord;

pub mod LifecycleEventHandler;
