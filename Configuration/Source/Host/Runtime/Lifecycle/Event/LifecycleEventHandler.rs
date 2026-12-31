//! # Host::Runtime::Lifecycle::Event::LifecycleEventHandler: lifecycle event handler callback
//!
//! ## Contract
//!
//! - `LifecycleEventHandler = fn(&str, LifecycleEvent) -> Result<()>`: callback
//!   receiving an extension id and an event.
//!
//! ## Limits
//!
//! - The alias is private to this module and is not used by `LifecycleManager`,
//!   which stores `LifecycleHandlerInfo` instead.

/// Callback invoked with an extension id and lifecycle event.
type LifecycleEventHandler = fn(&str, LifecycleEvent) -> Result<()>;

use anyhow::Result;

use crate::Host::Runtime::Lifecycle::Event::LifecycleEvent::EventLifecycleEvent as LifecycleEvent;
