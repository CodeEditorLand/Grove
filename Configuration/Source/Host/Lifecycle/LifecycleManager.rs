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

use std::{collections::HashMap, sync::Arc};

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
	handlers:Arc<RwLock<HashMap<String, LifecycleHandlerInfo>>>,

	/// Extension states
	states:Arc<RwLock<HashMap<String, LifecycleState>>>,

	/// Event history
	event_history:Arc<RwLock<Vec<LifecycleEventRecord>>>,
}

impl LifecycleManager {
	/// Create a new lifecycle manager
	pub fn new() -> Self {
		Self {
			handlers:Arc::new(RwLock::new(HashMap::new())),

			states:Arc::new(RwLock::new(HashMap::new())),

			event_history:Arc::new(RwLock::new(Vec::new())),
		}
	}

	/// Register an extension for lifecycle management

	pub async fn register_extension(
		&self,

		extension_id:&str,

		initial_state:LifecycleState,
	) -> Result<()> {
		dev_log!(
			"extensions",
			"Registering extension for lifecycle management: {}",
			extension_id
		);

		let mut handlers = self.handlers.write().await;

		handlers.insert(
			extension_id.to_string(),
			LifecycleHandlerInfo {
				extension_id:extension_id.to_string(),
				state:initial_state,
				supported_events:vec![
					LifecycleEvent::Initialize,
					LifecycleEvent::Start,
					LifecycleEvent::Stop,
					LifecycleEvent::Dispose,
				],
				last_state_change:Some(
					std::time::SystemTime::now()
						.duration_since(std::time::UNIX_EPOCH)
						.map(|d| d.as_secs())
						.unwrap_or(0),
				),
			},
		);

		let mut states = self.states.write().await;

		states.insert(extension_id.to_string(), initial_state);

		dev_log!("extensions", "Extension registered: {}", extension_id);

		Ok(())
	}

	/// Unregister an extension from lifecycle management

	pub async fn unregister_extension(&self, extension_id:&str) -> Result<()> {
		dev_log!(
			"extensions",
			"Unregistering extension from lifecycle management: {}",
			extension_id
		);

		let mut handlers = self.handlers.write().await;

		handlers.remove(extension_id);

		let mut states = self.states.write().await;

		states.remove(extension_id);

		dev_log!("extensions", "Extension unregistered: {}", extension_id);

		Ok(())
	}

	/// Get the current state of an extension
	pub async fn get_state(&self, extension_id:&str) -> Option<LifecycleState> {
		self.states.read().await.get(extension_id).copied()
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
			self.get_state(extension_id).await.ok_or_else(|| {
				anyhow::anyhow!("Extension not found: {}", extension_id)
			})?;

		// Clone event for later use before moving it
		let event_clone = event.clone();

		// Determine new state based on event
		let new_state = self.determine_next_state(current_state, event)?;

		// Perform state transition (in real implementation, this would call
		// extension)
		self.perform_state_transition(
			extension_id,
			event_clone.clone(),
			new_state,
		)
		.await?;

		let elapsed_ms = start.elapsed().as_millis() as u64;

		// Record event
		let record = LifecycleEventRecord {
			extension_id:extension_id.to_string(),

			event:event_clone,

			previous_state:current_state,

			new_state,

			timestamp:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),

			duration_ms:elapsed_ms,

			success:true,

			error:None,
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
	fn determine_next_state(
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
	async fn perform_state_transition(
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
		let mut handlers = self.handlers.write().await;

		match handlers.get_mut(extension_id) {
			Some(handler) => {
				handler.state = new_state;

				handler.last_state_change = Some(
					std::time::SystemTime::now()
						.duration_since(std::time::UNIX_EPOCH)
						.map(|d| d.as_secs())
						.unwrap_or(0),
				);
			},

			None => {},
		}

		let mut states = self.states.write().await;

		states.insert(extension_id.to_string(), new_state);

		Ok(())
	}

	/// Trigger a lifecycle event for an extension

	pub async fn trigger_event(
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
	pub async fn get_event_history(&self) -> Vec<LifecycleEventRecord> {
		self.event_history.read().await.clone()
	}

	/// Get event history for a specific extension
	pub async fn get_event_history_for_extension(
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
	pub async fn get_registered_extensions(&self) -> Vec<String> {
		self.handlers.read().await.keys().cloned().collect()
	}

	/// Get extensions in a specific state
	pub async fn get_extensions_in_state(
		&self,

		state:LifecycleState,
	) -> Vec<String> {
		self.states
			.read()
			.await
			.iter()
			.filter(|(_, s)| *s == &state)
			.map(|(id, _)| id.clone())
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
