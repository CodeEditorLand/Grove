//! # Host::Runtime::Lifecycle::State::LifecycleManager: extension lifecycle state machine
//!
//! ## Contract
//!
//! - `Methods::Registration::RegisterExtension(<ExtensionID>, <InitialState>)
//!   -> Result<()>`: records a handler with the seven base events and the
//!   initial state.
//! - `Methods::Transition::transition(<ExtensionID>, <Event>) ->
//!   Result<LifecycleState>`: refuses an unknown extension, an event outside
//!   the extension's `supported_events`, and an illegal state/event pair
//!   (mechanism: `Result` from `DetermineNextState`); on success updates state
//!   and appends a record.
//! - `DetermineNextState` accepts `Created + Initialize`, `Initializing +
//!   Start`, `Running + Suspend`, `Suspending + any`, `Suspended + Resume`,
//!   `Suspended + Reload`, `Suspended + Stop`, `Running + Stop`, `Stopping +
//!   any`, `Stopped|Suspended|Error + Dispose`, `Disposing + any` and `Running
//!   + Reload`; everything else is an error.
//! - `MUST` append a history record for every successful transition and none
//!   for a refused one; a refused transition leaves the state unchanged.
//! - `Methods::Registration::RegisterCallback(<ExtensionID>, <Callback>)`:
//!   registers a callback run after each successful transition with `(event,
//!   previous, next)`; a callback returning `Err` moves the extension to
//!   `LifecycleState::Error`, appends a failed history record (`success:
//!   false`, `error: Some(...)`) and returns the error.
//!
//! ## Limits
//!
//! - `Methods::Transition::PerformStateTransition` updates the handler and
//!   state map; callbacks run after it and a failing callback drives the
//!   extension to `Error`.
//! - `RegisterExtension` overwrites an existing registration and its state; it
//!   records the seven base events as `supported_events`.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `LifecycleCallback`, `LifecycleHandlerInfo`.
//! - `Default`: the `Default` impl.
//! - `Methods`: `Construction`, `Queries`, `Registration`, `Transition`.
//! - `Tests`: the lifecycle tests.

pub mod Contract;

pub mod Default;

pub mod Methods;

#[cfg(test)]
mod Tests;

/// Lifecycle manager for extension lifecycle
pub struct StateLifecycleManager {

	/// Event handlers
	pub(in crate::Host::Runtime::Lifecycle::State::LifecycleManager) handlers:
		Arc<BBTreeMap<String, LifecycleHandlerInfo>>,

	/// Extension states
	pub(in crate::Host::Runtime::Lifecycle::State::LifecycleManager) states:
		Arc<BBTreeMap<String, LifecycleState>>,

	/// Event history
	pub(in crate::Host::Runtime::Lifecycle::State::LifecycleManager) event_history:
		Arc<RwLock<Vec<LifecycleEventRecord>>>,

	/// Transition callbacks keyed by extension id
	pub(in crate::Host::Runtime::Lifecycle::State::LifecycleManager) callbacks:
		Arc<std::sync::RwLock<BBTreeMap<String, Vec<LifecycleCallback>>>>,
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use anyhow::Result;

use tokio::sync::RwLock;

use crate::{
	Host::Runtime::Lifecycle::{
		Event::{
			LifecycleEvent::EventLifecycleEvent as LifecycleEvent,
			LifecycleEventRecord::EventLifecycleEventRecord as LifecycleEventRecord,
		},
		State::{
			LifecycleManager::Contract::{
				LifecycleCallback::ContractLifecycleCallback as LifecycleCallback,
				LifecycleHandlerInfo::ContractLifecycleHandlerInfo as LifecycleHandlerInfo,
			},
			LifecycleState::StateLifecycleState as LifecycleState,
		},
	},
	dev_log,
};
