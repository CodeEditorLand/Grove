//! # Host::Runtime::Lifecycle: lifecycle module
//!
//! ## Contract
//!
//! - Schema index: declares the categories `Event` (`LifecycleEvent`,
//!   `LifecycleEventHandler`, `LifecycleEventRecord`) and `State`
//!   (`LifecycleState`, `LifecycleManager`); holds no definition of its own.
//! - `MUST NOT` hold a definition at the index: each child has its own file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `LifecycleManager` owns
//!   transitions.
//!
//! Schema index: `Lifecycle` declares its category children.

pub mod Event;

pub mod State;
