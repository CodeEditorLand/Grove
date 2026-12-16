//! # crate::Host::Lifecycle::LifecycleEventHandler: Lifecycle event handler callback
//!
//! ## What this is
//!
//! Lifecycle event handler callback
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use anyhow::Result;

use crate::Host::Lifecycle::LifecycleEvent::Enum as LifecycleEvent;

/// Lifecycle event handler callback
type LifecycleEventHandler = fn(&str, LifecycleEvent) -> Result<()>;
