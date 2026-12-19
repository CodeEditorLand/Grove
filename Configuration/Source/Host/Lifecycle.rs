//! # Host::Lifecycle: lifecycle module
//!
//! ## Contract
//!
//! - Schema index: declares `LifecycleEvent`, `LifecycleState`,
//!   `LifecycleEventHandler`, `LifecycleManager` and `LifecycleEventRecord`;
//!   holds no definition of its own.
//! - `MUST NOT` hold a definition at the index: each child has its own file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `LifecycleManager` owns
//!   transitions.
//!
//! Schema index: `Lifecycle` declares its child modules.

pub mod LifecycleEvent;

pub mod LifecycleState;

pub mod LifecycleEventHandler;

pub mod LifecycleManager;

pub mod LifecycleEventRecord;
