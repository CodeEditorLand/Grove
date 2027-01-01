//! # Host::Runtime::Lifecycle::State::LifecycleManager::Contract::LifecycleCallback: transition callback
//!
//! ## Contract
//!
//! - `ContractLifecycleCallback`: `Arc<dyn Fn(&LifecycleEvent, LifecycleState, LifecycleState) ->
//!   Result<()> + Send + Sync>`.
//!
//! ## Limits
//!
//! - Shared callback; returning `Err` rolls the transition back.

/// Callback invoked after a successful transition with
/// `(event, previous_state, next_state)`; returning `Err` rolls the
/// transition back.
pub type ContractLifecycleCallback = Arc<
	dyn Fn(&LifecycleEvent, LifecycleState, LifecycleState) -> Result<()>
		+ Send
		+ Sync,

>;

use std::sync::Arc;

use anyhow::Result;

use crate::Host::Runtime::Lifecycle::{
	Event::LifecycleEvent::EventLifecycleEvent as LifecycleEvent,
	State::LifecycleState::StateLifecycleState as LifecycleState,
};
