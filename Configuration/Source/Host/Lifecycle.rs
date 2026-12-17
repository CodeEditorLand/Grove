//! # crate::Host::Lifecycle: schema index
//!
//! ## What this is
//!
//! Declares the children of this module. Every definition lives in its own
//! file beside this one; the index holds none of them.
//!
//! ## What it refuses
//!
//! - A definition at the index: each one has its own address, so this file
//!   cannot become a second home for any of them.
//!
//! Schema index: `Lifecycle` declares its child modules.

pub mod LifecycleEvent;

pub mod LifecycleState;

pub mod LifecycleEventHandler;

pub mod LifecycleManager;

pub mod LifecycleEventRecord;
