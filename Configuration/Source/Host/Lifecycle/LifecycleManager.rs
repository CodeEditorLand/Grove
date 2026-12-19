//! # crate::Host::Lifecycle::LifecycleManager: Lifecycle manager for extension lifecycle
//!
//! ## What this is
//!
//! Lifecycle manager for extension lifecycle
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::Result;
use tokio::sync::RwLock;

use crate::{
	Host::Lifecycle::{
		LifecycleEvent::Enum as LifecycleEvent,
		LifecycleEventRecord::Struct as LifecycleEventRecord,
		LifecycleState::Enum as LifecycleState,
	},
	dev_log,
};

/// Lifecycle manager for extension lifecycle
pub struct LifecycleManager {
	/// Event handlers
	handlers:Arc<BBTreeMap<String, LifecycleHandlerInfo>>,

	/// Extension states
	states:Arc<BBTreeMap<String, LifecycleState>>,

	/// Event history
	event_history:Arc<RwLock<Vec<LifecycleEventRecord>>>,
}

impl LifecycleManager {
	/// Create a new lifecycle manager
	pub fn new() -> Self {
		Self {
			event_history:Arc::new(RwLock::new(Vec::new())),

			handlers:Arc::new(BBTreeMap::new()),

			states:Arc::new(BBTreeMap::new()),
		}
	}

	/// Register an extension for lifecycle management

	pub async fn RegisterExtension(
		&self,

		extension_id:&str,

		initial_state:LifecycleState,
	) -> Result<()> {
		dev_log!(
			"extensions",
			"Registering extension for lifecycle management: {}",
			extension_id
		);

		let _ = self.handlers.insert(
			extension_id.to_string(),
			LifecycleHandlerInfo {
				extension_id:extension_id.to_string(),
				last_state_change:Some(
					std::time::SystemTime::now()
						.duration_since(std::time::UNIX_EPOCH)
						.map(|d| d.as_secs())
						.unwrap_or(0),
				),
				state:initial_state,
				supported_events:vec![
					LifecycleEvent::Initialize,
					LifecycleEvent::Start,
					LifecycleEvent::Stop,
					LifecycleEvent::Dispose,
				],
			},
		);

		let _ = self.states.insert(extension_id.to_string(), initial_state);

		dev_log!("extensions", "Extension registered: {}", extension_id);

		Ok(())
	}

	/// Unregister an extension from lifecycle management

	pub async fn UnregisterExtension(&self, extension_id:&str) -> Result<()> {
		dev_log!(
			"extensions",
			"Unregistering extension from lifecycle management: {}",
			extension_id
		);

		self.handlers.remove(extension_id);

		self.states.remove(extension_id);

		dev_log!("extensions", "Extension unregistered: {}", extension_id);

		Ok(())
	}

	/// Get the current state of an extension
	pub async fn GetState(&self, extension_id:&str) -> Option<LifecycleState> {
		self.states.read(extension_id, |_, state| *state)
	}

	/// Transition an extension to a new state

	pub async fn transition(
		&self,

		extension_id:&str,

		event:LifecycleEvent,
	) -> Result<LifecycleState> {
		dev_log!(
			"lifecycle",
			"Transitioning extension {} with event: {:?}",
			extension_id,
			event
		);

		let start = std::time::Instant::now();

		// Get current state
		let current_state =
			self.GetState(extension_id).await.ok_or_else(|| {
				anyhow::anyhow!("Extension not found: {}", extension_id)
			})?;

		// Clone event for later use before moving it
		let event_clone = event.clone();

		// Determine new state based on event
		let new_state = self.DetermineNextState(current_state, event)?;

		// Perform state transition (in real implementation, this would call
		// extension)
		self.PerformStateTransition(
			extension_id,
			event_clone.clone(),
			new_state,
		)
		.await?;

		let elapsed_ms = start.elapsed().as_millis() as u64;

		// Record event
		let record = LifecycleEventRecord {
			duration_ms:elapsed_ms,

			error:None,

			event:event_clone,

			extension_id:extension_id.to_string(),

			new_state,

			previous_state:current_state,

			success:true,

			timestamp:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),
		};

		self.event_history.write().await.push(record);

		dev_log!(
			"lifecycle",
			"Extension {} transitioned from {:?} to {:?} in {}ms",
			extension_id,
			current_state,
			new_state,
			elapsed_ms
		);

		Ok(new_state)
	}

	/// Determine the next state based on current state and event
	fn DetermineNextState(
		&self,

		current_state:LifecycleState,

		event:LifecycleEvent,
	) -> Result<LifecycleState> {
		match (current_state, event.clone()) {
			(LifecycleState::Created, LifecycleEvent::Initialize) => {
				Ok(LifecycleState::Initializing)
			},

			(LifecycleState::Initializing, LifecycleEvent::Start) => {
				Ok(LifecycleState::Running)
			},

			(LifecycleState::Running, LifecycleEvent::Suspend) => {
				Ok(LifecycleState::Suspending)
			},

			(LifecycleState::Suspending, _) => Ok(LifecycleState::Suspended),

			(LifecycleState::Suspended, LifecycleEvent::Resume) => {
				Ok(LifecycleState::Running)
			},

			(LifecycleState::Running, LifecycleEvent::Stop) => {
				Ok(LifecycleState::Stopping)
			},

			(LifecycleState::Stopping, _) => Ok(LifecycleState::Stopped),

			(
				LifecycleState::Stopped | LifecycleState::Suspended,
				LifecycleEvent::Dispose,
			) => Ok(LifecycleState::Disposing),

			(LifecycleState::Disposing, _) => Ok(LifecycleState::Disposed),

			(LifecycleState::Running, LifecycleEvent::Reload) => {
				Ok(LifecycleState::Running)
			},

			_ => {
				Err(anyhow::anyhow!(
					"Invalid transition from {:?} with event {:?}",
					current_state,
					event
				))
			},
		}
	}

	/// Perform actual state transition
	async fn PerformStateTransition(
		&self,

		extension_id:&str,

		event:LifecycleEvent,

		new_state:LifecycleState,
	) -> Result<()> {
		// In real implementation, this would:
		// 1. Call the extension's lifecycle handler
		// 2. Handle any errors
		// 3. Rollback on failure

		dev_log!(
			"lifecycle",
			"Performing state transition for extension {}: {:?} -> {:?}",
			extension_id,
			event,
			new_state
		);

		// Update state
		self.handlers.update(extension_id, |_, handler| {
			handler.state = new_state;

			handler.last_state_change = Some(
				std::time::SystemTime::now()
					.duration_since(std::time::UNIX_EPOCH)
					.map(|d| d.as_secs())
					.unwrap_or(0),
			);
		});

		let _ = self.states.insert(extension_id.to_string(), new_state);

		Ok(())
	}

	/// Trigger a lifecycle event for an extension

	pub async fn TriggerEvent(
		&self,

		extension_id:&str,

		event:LifecycleEvent,
	) -> Result<()> {
		dev_log!(
			"lifecycle",
			"Triggering lifecycle event for {}: {:?}",
			extension_id,
			event
		);

		self.transition(extension_id, event).await?;

		Ok(())
	}

	/// Get event history
	pub async fn GetEventHistory(&self) -> Vec<LifecycleEventRecord> {
		self.event_history.read().await.clone()
	}

	/// Get event history for a specific extension
	pub async fn GetEventHistoryForExtension(
		&self,

		extension_id:&str,
	) -> Vec<LifecycleEventRecord> {
		self.event_history
			.read()
			.await
			.iter()
			.filter(|r| r.extension_id == extension_id)
			.cloned()
			.collect()
	}

	/// Get all registered extensions
	pub async fn GetRegisteredExtensions(&self) -> Vec<String> {
		self.handlers.range_cloned::<String, _>(..).map(|(Id, _)| Id).collect()
	}

	/// Get extensions in a specific state
	pub async fn GetExtensionsInState(
		&self,

		state:LifecycleState,
	) -> Vec<String> {
		self.states
			.range_cloned::<String, _>(..)
			.filter(|(_, s)| *s == state)
			.map(|(Id, _)| Id)
			.collect()
	}
}

impl Default for LifecycleManager {
	fn default() -> Self { Self::new() }
}

// Implementation detail: `LifecycleHandlerInfo` is private to this file and is
// read only by the manager above it, so it does not get a module of its own.
/// Information about a lifecycle handler
#[derive(Debug, Clone)]
struct LifecycleHandlerInfo {
	/// Extension ID
	extension_id:String,

	/// Current state
	state:LifecycleState,

	/// Supported events
	supported_events:Vec<LifecycleEvent>,

	/// Last state change timestamp
	last_state_change:Option<u64>,
}
