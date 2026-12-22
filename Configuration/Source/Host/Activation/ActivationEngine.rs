//! # Host::Activation::ActivationEngine: extension activation orchestration
//!
//! ## Contract
//!
//! - `ActivationEngine::new(<ExtensionManager>, <Config>) -> Self`: sizes the
//!   permit pool from `HostConfig::ActivationConcurrency` and starts with no
//!   handlers or history.
//! - `activate(<ExtensionID>) -> Result<ActivationResult>`: refuses an unknown
//!   extension (mechanism: `Result`); returns an immediate success with
//!   `time_ms: 0` when already active; otherwise parses events, runs
//!   `PerformActivation`, records the outcome, sets state `Activated` and
//!   registers the handler.
//! - `PerformActivation`: WASM extensions compile and instantiate through the
//!   module loader (`InstantiateCompiled`, so per-load engine options are
//!   honoured) and call the `activate` export on a blocking thread behind one
//!   `activation_slots` permit; the live guest is then registered with the
//!   engine's `GuestEventDispatcher` so host events and provider callbacks can
//!   reach it. Non-WASM extensions return success without loading anything.
//! - `TriggerActivation(<Event>, <Context>) -> Result<Vec<ActivationResult>>`:
//!   matches inactive handlers with `ShouldActivate` and activates each,
//!   turning an activation error into a failed `ActivationResult` entry.
//! - `Events() -> &Arc<GuestEventDispatcher>` exposes the live-guest
//!   dispatcher; `DispatchEvent(<ExtensionID>, <Event>, <Payload>)` targets one
//!   guest and `DispatchEventToActive(<Event>, <Payload>)` targets every active
//!   handler's guest; `CallProvider(<ExtensionID>, <Provider>, <Id>,
//!   <Callback>, <Args>)` runs a provider request/response callback.
//! - `MUST` hold one semaphore permit for the whole guest lifecycle and record
//!   a failed activation before returning its error.
//! - Refuses a guest trap or missing export as a typed `ActivationError` boxed
//!   into the returned error (mechanism: `Result` with `map_err`).
//!
//! ## Limits
//!
//! - `TriggerActivation` converts a failure into `ActivationResult::error`
//!   formatted with `{:#}`, losing the typed `ActivationError`.
//! - A failed activation in `activate` is recorded, the extension state is set
//!   to `Error` and the handler is not marked active.
//! - The engine does not build an `ActivationReport`; `ExtensionHost` does.
//! - A live guest keeps its store and memory after activation; `deactivate`
//!   unregisters and drops it. Event dispatch is fire-and-forget.

use std::sync::Arc;

use bbtree::BBTreeMap;
use anyhow::{Context, Result};
use tokio::sync::{RwLock, Semaphore};

use crate::{
	Host::{
		Activation::{
			ActivationContext,
			ActivationError::ActivationError,
			ActivationEvent,
			ActivationHandler,
			ActivationRecord,
			Result::ActivationResult,
			WildMatch,
		},
		Config::HostConfig,
		ExtensionManager::{
			ExtensionManagerImpl,
			ExtensionState,
			ExtensionType,
		},
	},
	WASM::{
		EventDispatcher::{
			EventDispatchResult,
			GuestEventDispatcher,
		},
		ModuleLoader::ModuleLoaderImpl,
	},
	dev_log,
};

/// Activation engine for managing extension activation
pub struct ActivationEngine {
	/// Extension manager
	extension_manager:Arc<ExtensionManagerImpl>,

	/// Module loader - used for the WASM activation path
	module_loader:Arc<ModuleLoaderImpl>,

	/// Host configuration
	config:HostConfig,

	/// How many guest activations may run at once
	activation_bound:usize,

	/// Blocking-thread permits for guest activation
	///
	/// Each running guest holds one permit for the whole `activate` call, so
	/// the number of guests occupying blocking threads cannot exceed
	/// `activation_bound`.
	activation_slots:Arc<Semaphore>,

	/// Event handlers mapping
	event_handlers:Arc<BBTreeMap<String, ActivationHandler::ActivationHandler>>,

	/// Activation history
	activation_history:Arc<RwLock<Vec<ActivationRecord::Struct>>>,

	/// Live WASM guests and host-to-guest event/callback delivery.
	events:Arc<GuestEventDispatcher>,
}

impl ActivationEngine {
	/// Create a new activation engine
	pub fn new(
		extension_manager:Arc<ExtensionManagerImpl>,

		config:HostConfig,
	) -> Self {
		use crate::WASM::ModuleLoader::ModuleLoaderImpl;

		let runtime = extension_manager.WASMRuntime();

		let module_loader = Arc::new(ModuleLoaderImpl::new(
			Arc::clone(runtime),
			runtime.config().clone(),
		));

		let activation_bound = config.ActivationConcurrency();

		Self {
			activation_bound,

			activation_history:Arc::new(RwLock::new(Vec::new())),

			activation_slots:Arc::new(Semaphore::new(activation_bound)),

			config,

			event_handlers:Arc::new(BBTreeMap::new()),

			events:Arc::new(GuestEventDispatcher::new()),

			extension_manager,

			module_loader,
		}
	}

	/// Number of guest activations this engine will run at once
	///
	/// The same value sizes the permit pool, so this is the bound the
	/// `activate` call actually runs under, not a declaration beside it.
	pub fn MaxConcurrentActivations(&self) -> usize { self.activation_bound }

	/// The dispatcher that owns live WASM guests for event delivery.
	pub fn Events(&self) -> &Arc<GuestEventDispatcher> { &self.events }

	/// Deliver one event notification to one activated extension's guest.
	pub async fn DispatchEvent(
		&self,

		extension_id:&str,

		event:&str,

		payload:&serde_json::Value,
	) -> Result<EventDispatchResult> {
		self.events.DispatchEvent(extension_id, event, payload).await
	}

	/// Deliver one event to every active extension's guest.
	pub async fn DispatchEventToActive(
		&self,

		event:&str,

		payload:&serde_json::Value,
	) -> Vec<EventDispatchResult> {
		let mut Active:Vec<String> = Vec::new();

		let _ = self.event_handlers.scan::<String, ()>(.., |Id, Handler| {
			if Handler.is_active {
				Active.push(Id.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		let mut Results = Vec::new();

		for extension_id in Active {
			match self.events.DispatchEvent(&extension_id, event, payload).await
			{
				Ok(result) => Results.push(result),

				Err(error) => {
					Results.push(EventDispatchResult {
						delivered:false,
						duration_ms:0,
						error:Some(error.to_string()),
						event:event.to_string(),
						extension_id,
						handler:None,
						status:None,
					});
				},
			}
		}

		Results
	}

	/// Call a provider callback on one activated extension's guest.
	pub async fn CallProvider(
		&self,

		extension_id:&str,

		provider:&str,

		id:&str,

		callback:&str,

		args:serde_json::Value,
	) -> Result<Option<serde_json::Value>> {
		self.events
			.CallProvider(extension_id, provider, id, callback, args)
			.await
	}

	/// Activate an extension
	pub async fn activate(
		&self,

		extension_id:&str,
	) -> Result<ActivationResult> {
		dev_log!("extensions", "Activating extension: {}", extension_id);

		let start = std::time::Instant::now();

		// Get extension info
		let extension_info = self
			.extension_manager
			.GetExtension(extension_id)
			.await
			.ok_or_else(|| {
				anyhow::anyhow!("Extension not found: {}", extension_id)
			})?;

		// Check if already active
		let AlreadyActive = self
			.event_handlers
			.read(extension_id, |_, handler| handler.is_active)
			.unwrap_or(false);

		if AlreadyActive {
			dev_log!(
				"extensions",
				"warn: extension already active: {}",
				extension_id
			);

			return Ok(ActivationResult {
				contributes:Vec::new(),
				error:None,
				extension_id:extension_id.to_string(),
				success:true,
				time_ms:0,
			});
		}

		// Parse activation events
		let activation_events:Result<Vec<ActivationEvent::ActivationEvent>> =
			extension_info
				.activation_events
				.iter()
				.map(|e| ActivationEvent::ActivationEvent::FromStr(e))
				.collect();

		let activation_events = activation_events
			.with_context(|| "Failed to parse activation events")?;

		// Create activation context
		let context = ActivationContext::ActivationContext::default();

		// Run the activation through the extension-type dispatcher.
		let activation_result = G!(Take_Ok(
			self.PerformActivation(extension_id, &context).await,
			result,
			error,
			{
				// A failed activation is still an activation: it is
				// recorded before the error is returned, so the history is
				// not a list of successes only.
				self.RecordActivation(
					extension_id,
					&extension_info.activation_events,
					start.elapsed().as_millis() as u64,
					false,
					Some(format!("{:#}", error)),
				)
				.await;

				// Mark the extension as errored so a retry or a status
				// read sees the failed activation.
				let _ = self
					.extension_manager
					.UpdateState(extension_id, ExtensionState::Error)
					.await;

				return Err(error.context("Activation failed"));
			}
		));

		let elapsed_ms = start.elapsed().as_millis() as u64;

		// Record activation, keeping the timestamp for the event handler
		let activation_timestamp = self
			.RecordActivation(
				extension_id,
				&extension_info.activation_events,
				elapsed_ms,
				activation_result.success,
				activation_result.error.clone(),
			)
			.await;

		// Update extension state
		self.extension_manager
			.UpdateState(extension_id, ExtensionState::Activated)
			.await?;

		self.extension_manager.RecordActivationTime(elapsed_ms).await;

		// Register handler
		let _ = self.event_handlers.insert(
			extension_id.to_string(),
			ActivationHandler::ActivationHandler {
				activation_function:"activate".to_string(),
				Events:activation_events,
				extension_id:extension_id.to_string(),
				is_active:true,
				last_activation:Some(activation_timestamp),
			},
		);

		dev_log!(
			"extensions",
			"Extension activated in {}ms: {}",
			elapsed_ms,
			extension_id
		);

		Ok(ActivationResult {
			contributes:extension_info.capabilities.clone(),
			error:activation_result.error,
			extension_id:extension_id.to_string(),
			success:activation_result.success,
			time_ms:elapsed_ms,
		})
	}

	/// Append one entry to the activation history
	///
	/// Returns the timestamp the record was stamped with, which the event
	/// handler keeps as its `last_activation`.
	async fn RecordActivation(
		&self,

		extension_id:&str,

		Events:&[String],

		duration_ms:u64,

		success:bool,

		error:Option<String>,
	) -> u64 {
		let record = ActivationRecord::Struct {
			duration_ms,

			error,

			Events:Events.to_vec(),

			extension_id:extension_id.to_string(),

			success,

			timestamp:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),
		};

		let timestamp = record.timestamp;

		self.activation_history.write().await.push(record);

		timestamp
	}

	/// Deactivate an extension
	pub async fn deactivate(&self, extension_id:&str) -> Result<()> {
		dev_log!("extensions", "Deactivating extension: {}", extension_id);

		// Remove handler
		self.event_handlers.remove(extension_id);

		// Drop the live guest so its store and memory are released.
		self.events.UnregisterGuest(extension_id);

		// Update extension state
		self.extension_manager
			.UpdateState(extension_id, ExtensionState::Deactivated)
			.await?;

		dev_log!("extensions", "Extension deactivated: {}", extension_id);

		Ok(())
	}

	/// Trigger activation for certain events
	///
	/// Returns one result per extension the event reached, including the ones
	/// that failed to activate: a failure is carried in the entry's `error`
	/// instead of being logged and dropped.
	pub async fn TriggerActivation(
		&self,

		event:&str,

		_context:&ActivationContext::ActivationContext,
	) -> Result<Vec<ActivationResult>> {
		dev_log!("extensions", "Triggering activation for event: {}", event);

		let activation_event =
			ActivationEvent::ActivationEvent::FromStr(event)?;

		let mut Matches:Vec<String> = Vec::new();

		let _ = self.event_handlers.scan::<String, ()>(
			..,
			|ExtensionID, handler| {
				// Check if extension should activate on this event
				if !handler.is_active
					&& self.ShouldActivate(&activation_event, &handler.Events)
				{
					Matches.push(ExtensionID.clone());
				}

				std::ops::ControlFlow::Continue(())
			},
		);

		let mut results = Vec::new();

		for extension_id in Matches {
			dev_log!(
				"extensions",
				"Activating extension {} for event: {}",
				extension_id,
				event
			);

			match self.activate(&extension_id).await {
				Ok(result) => results.push(result),

				Err(error) => {
					dev_log!(
						"extensions",
						"warn: failed to activate extension {} for event {}: \
						 {:#}",
						extension_id,
						event,
						error
					);

					// The result list is the caller's only view of this
					// event, so a failure is an entry, not a log line.
					results.push(ActivationResult {
						contributes:Vec::new(),
						error:Some(format!("{:#}", error)),
						extension_id:extension_id.clone(),
						success:false,
						time_ms:0,
					});
				},
			}
		}

		Ok(results)
	}

	/// Check if extension should activate for given event
	fn ShouldActivate(
		&self,

		activation_event:&ActivationEvent::ActivationEvent,

		Events:&[ActivationEvent::ActivationEvent],
	) -> bool {
		Events.iter().any(|e| {
			match (e, activation_event) {
				(ActivationEvent::ActivationEvent::Star, _) => true,
				(ActivationEvent::ActivationEvent::Custom(pattern), _) => {
					WildMatch::WildMatch::new(pattern)
						.matches(activation_event.ToString().as_str())
				},
				_ => e == activation_event,
			}
		})
	}

	/// Perform actual activation - dispatches by extension type.
	/// WASM extensions are loaded via ModuleLoaderImpl and their exported
	/// `activate` function is called through a wasmtime typed func.
	/// Non-WASM extensions are deferred to the host (Cocoon/Node).
	///
	/// Guest failures leave here as a typed `ActivationError` boxed in the
	/// returned error, so the trap survives to whoever decides the exit code.
	///
	/// The guest lifecycle runs on blocking threads, never on a reactor
	/// worker: the loader reads and compiles the module on one, then the
	/// store, the instantiation and the `activate` call run on another
	/// behind one permit from `activation_slots`. A spinning guest occupies
	/// a thread from that pool instead of a reactor worker, and N concurrent
	/// callers cannot allocate N stores before the bound throttles them.
	async fn PerformActivation(
		&self,

		extension_id:&str,

		_context:&ActivationContext::ActivationContext,
	) -> Result<ActivationResult> {
		let extension_info = G!(Take_Some_Or(
			self.extension_manager.GetExtension(extension_id).await,
			info,
			{
				return Err(anyhow::anyhow!(
					"Extension not found: {}",
					extension_id
				));
			}
		));

		match extension_info.extension_type {
			ExtensionType::WASM => {
				// The loader reads, validates and compiles on a blocking
				// thread and hands back the compiled `Module`, so no cranelift
				// work runs on a reactor worker and the bytes are compiled
				// once per activation instead of once here and once below.
				let compiled = self
					.module_loader
					.LoadFromFile(&extension_info.entry_point)
					.await
					.with_context(|| {
						format!("Failed to load WASM for {}", extension_id)
					})?;

				let has_activate = compiled
					.metadata
					.exported_functions
					.iter()
					.any(|f| f == "activate");

				let loader = Arc::clone(&self.module_loader);

				let events = Arc::clone(&self.events);

				let extension_id_owned = extension_id.to_string();

				// One permit for the whole guest lifecycle: the store does not
				// exist until the closure below creates it, so no caller can
				// hold a store (with its own memory ceiling and fuel budget)
				// outside the bound.
				let permit = Arc::clone(&self.activation_slots)
					.acquire_owned()
					.await
					.map_err(|_| {
						anyhow::anyhow!("activation permit pool closed")
					})?;

				// Everything that touches the guest runs on this blocking
				// thread, never on a reactor worker: the store, the
				// instantiation (which runs the module's start function) and
				// the `activate` call. Only the compiled module (with its
				// runtime and load options) crosses the boundary; the store,
				// the linker and the instance are created inside it, and the
				// live guest is handed to the event dispatcher before the
				// closure returns.
				//
				// The permit lives inside the closure, so it is released
				// when the guest returns, traps, or the blocking task
				// unwinds - every exit path, by RAII.
				let called = tokio::task::spawn_blocking(
					move || -> Result<bool, ActivationError> {
						let _permit = permit;

						let mut guest = loader
							.InstantiateCompiled(&compiled)
							.map_err(ActivationError::FromInstantiation)?;

						if !has_activate {
							events.RegisterGuest(&extension_id_owned, guest);

							return Ok(false);
						}

						// The trap keeps its own type here: a caller can tell
						// an exhausted budget from an `unreachable` without
						// parsing the rendered message.
						guest
							.instance
							.get_typed_func::<(), ()>(
								&mut guest.store,
								"activate",
							)
							.map_err(ActivationError::FromExport)?
							.call(&mut guest.store, ())
							.map_err(ActivationError::FromCall)?;

						events.RegisterGuest(&extension_id_owned, guest);

						Ok(true)
					},
				)
				.await
				.map_err(|error| {
					anyhow::anyhow!(
						"activation task did not complete: {}",
						error
					)
				})?
				.map_err(anyhow::Error::new)?;

				if called {
					dev_log!(
						"extensions",
						"WASM activate() called for {}",
						extension_id
					);
				} else {
					dev_log!(
						"extensions",
						"no activate export in WASM module for {}",
						extension_id
					);
				}

				Ok(ActivationResult {
					contributes:Vec::new(),
					error:None,
					extension_id:extension_id.to_string(),
					success:true,
					time_ms:0,
				})
			},

			ExtensionType::JavaScript
			| ExtensionType::Native
			| ExtensionType::Unknown => {
				dev_log!(
					"extensions",
					"non-WASM extension activation deferred to host: {}",
					extension_id
				);

				Ok(ActivationResult {
					contributes:Vec::new(),
					error:None,
					extension_id:extension_id.to_string(),
					success:true,
					time_ms:0,
				})
			},
		}
	}

	/// Get activation history
	pub async fn GetActivationHistory(&self) -> Vec<ActivationRecord::Struct> {
		self.activation_history.read().await.clone()
	}

	/// Get activation history for a specific extension
	pub async fn GetActivationHistoryForExtension(
		&self,

		extension_id:&str,
	) -> Vec<ActivationRecord::Struct> {
		self.activation_history
			.read()
			.await
			.iter()
			.filter(|r| r.extension_id == extension_id)
			.cloned()
			.collect()
	}
}
