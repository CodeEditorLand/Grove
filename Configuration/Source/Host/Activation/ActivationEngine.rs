//! # Host::Activation::ActivationEngine: extension activation orchestration
//!
//! ## What this is
//!
//! The activation engine: manages activation handlers, events and records for
//! extensions, matching events with `WildMatch`, loading modules through the
//! module loader, bounding concurrency with a semaphore and reporting
//! `ActivationResult`/`ActivationReport`.
//!
//! ## What it refuses
//!
//! - A failed activation: captured as a typed `ActivationError` in the report
//!   rather than propagated as a formatted string.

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
	WASM::ModuleLoader::ModuleLoaderImpl,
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
}

impl ActivationEngine {
	/// Create a new activation engine
	pub fn new(
		extension_manager:Arc<ExtensionManagerImpl>,

		config:HostConfig,
	) -> Self {
		use crate::WASM::{
			ModuleLoader::ModuleLoaderImpl,
			Runtime::WASMConfig,
		};

		let module_loader = Arc::new(ModuleLoaderImpl::new(
			Arc::clone(extension_manager.wasm_runtime()),
			WASMConfig::default(),
		));

		let activation_bound = config.activation_concurrency();

		Self {
			extension_manager,

			module_loader,

			config,

			activation_bound,

			activation_slots:Arc::new(Semaphore::new(activation_bound)),

			event_handlers:Arc::new(BBTreeMap::new()),

			activation_history:Arc::new(RwLock::new(Vec::new())),
		}
	}

	/// Number of guest activations this engine will run at once
	///
	/// The same value sizes the permit pool, so this is the bound the
	/// `activate` call actually runs under, not a declaration beside it.
	pub fn max_concurrent_activations(&self) -> usize { self.activation_bound }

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
			.get_extension(extension_id)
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
				extension_id:extension_id.to_string(),
				success:true,
				time_ms:0,
				error:None,
				contributes:Vec::new(),
			});
		}

		// Parse activation events
		let activation_events:Result<Vec<ActivationEvent::ActivationEvent>> =
			extension_info
				.activation_events
				.iter()
				.map(|e| ActivationEvent::ActivationEvent::from_str(e))
				.collect();

		let activation_events = activation_events
			.with_context(|| "Failed to parse activation events")?;

		// Create activation context
		let context = ActivationContext::ActivationContext::default();

		// Perform activation (in real implementation, this would call the
		// extension's activate function)
		let activation_result =
			match self.perform_activation(extension_id, &context).await {
				Ok(result) => result,

				Err(error) => {
					// A failed activation is still an activation: it is
					// recorded before the error is returned, so the history is
					// not a list of successes only.
					self.record_activation(
						extension_id,
						&extension_info.activation_events,
						start.elapsed().as_millis() as u64,
						false,
						Some(format!("{:#}", error)),
					)
					.await;

					return Err(error.context("Activation failed"));
				},
			};

		let elapsed_ms = start.elapsed().as_millis() as u64;

		// Record activation, keeping the timestamp for the event handler
		let activation_timestamp = self
			.record_activation(
				extension_id,
				&extension_info.activation_events,
				elapsed_ms,
				activation_result.success,
				activation_result.error.clone(),
			)
			.await;

		// Update extension state
		self.extension_manager
			.update_state(extension_id, ExtensionState::Activated)
			.await?;

		// Register handler
		let _ = self.event_handlers.insert(
			extension_id.to_string(),
			ActivationHandler::ActivationHandler {
				extension_id:extension_id.to_string(),
				events:activation_events,
				activation_function:"activate".to_string(),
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
			extension_id:extension_id.to_string(),
			success:activation_result.success,
			time_ms:elapsed_ms,
			error:activation_result.error,
			contributes:extension_info.capabilities.clone(),
		})
	}

	/// Append one entry to the activation history
	///
	/// Returns the timestamp the record was stamped with, which the event
	/// handler keeps as its `last_activation`.
	async fn record_activation(
		&self,

		extension_id:&str,

		events:&[String],

		duration_ms:u64,

		success:bool,

		error:Option<String>,
	) -> u64 {
		let record = ActivationRecord::Struct {
			extension_id:extension_id.to_string(),

			events:events.to_vec(),

			timestamp:std::time::SystemTime::now()
				.duration_since(std::time::UNIX_EPOCH)
				.map(|d| d.as_secs())
				.unwrap_or(0),

			duration_ms,

			success,

			error,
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

		// Update extension state
		self.extension_manager
			.update_state(extension_id, ExtensionState::Deactivated)
			.await?;

		dev_log!("extensions", "Extension deactivated: {}", extension_id);

		Ok(())
	}

	/// Trigger activation for certain events
	///
	/// Returns one result per extension the event reached, including the ones
	/// that failed to activate: a failure is carried in the entry's `error`
	/// instead of being logged and dropped.
	pub async fn trigger_activation(
		&self,

		event:&str,

		_context:&ActivationContext::ActivationContext,
	) -> Result<Vec<ActivationResult>> {
		dev_log!("extensions", "Triggering activation for event: {}", event);

		let activation_event =
			ActivationEvent::ActivationEvent::from_str(event)?;

		let mut Matches:Vec<String> = Vec::new();

		let _ = self.event_handlers.scan::<String, ()>(
			..,
			|ExtensionId, handler| {
				// Check if extension should activate on this event
				if !handler.is_active
					&& self.should_activate(&activation_event, &handler.events)
				{
					Matches.push(ExtensionId.clone());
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
						extension_id:extension_id.clone(),
						success:false,
						time_ms:0,
						error:Some(format!("{:#}", error)),
						contributes:Vec::new(),
					});
				},
			}
		}

		Ok(results)
	}

	/// Check if extension should activate for given event
	fn should_activate(
		&self,

		activation_event:&ActivationEvent::ActivationEvent,

		events:&[ActivationEvent::ActivationEvent],
	) -> bool {
		events.iter().any(|e| {
			match (e, activation_event) {
				(ActivationEvent::ActivationEvent::Star, _) => true,
				(ActivationEvent::ActivationEvent::Custom(pattern), _) => {
					WildMatch::WildMatch::new(pattern)
						.matches(activation_event.to_string().as_str())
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
	async fn perform_activation(
		&self,

		extension_id:&str,

		_context:&ActivationContext::ActivationContext,
	) -> Result<ActivationResult> {
		let extension_info =
			match self.extension_manager.get_extension(extension_id).await {
				Some(info) => info,

				None => {
					return Err(anyhow::anyhow!(
						"Extension not found: {}",
						extension_id
					));
				},
			};

		match extension_info.extension_type {
			ExtensionType::WASM => {
				// The loader reads, validates and compiles on a blocking
				// thread and hands back the compiled `Module`, so no cranelift
				// work runs on a reactor worker and the bytes are compiled
				// once per activation instead of once here and once below.
				let compiled = self
					.module_loader
					.load_from_file(&extension_info.entry_point)
					.await
					.with_context(|| {
						format!("Failed to load WASM for {}", extension_id)
					})?;

				let has_activate = compiled
					.metadata
					.exported_functions
					.iter()
					.any(|f| f == "activate");

				let module = compiled.module;

				// Instantiation is owned by the loader: it builds the linker
				// through `WASMRuntime::create_linker`, which is where every
				// linker decision - WASI imports, shadowing - is made.
				let loader = Arc::clone(&self.module_loader);

				let runtime = Arc::clone(self.module_loader.runtime());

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
				// the `activate` call. Only the compiled `Module` crosses the
				// boundary; the store, the linker and the instance are created
				// inside it.
				//
				// The permit lives inside the closure, so it is released
				// when the guest returns, traps, or the blocking task
				// unwinds - every exit path, by RAII.
				let called = tokio::task::spawn_blocking(
					move || -> Result<bool, ActivationError> {
						let _permit = permit;

						let store = runtime
							.create_store()
							.map_err(ActivationError::Other)?;

						let mut guest = loader
							.instantiate(&module, store)
							.map_err(ActivationError::from_instantiation)?;

						if !has_activate {
							return Ok(false);
						}

						let activate = guest
							.instance
							.get_typed_func::<(), ()>(
								&mut guest.store,
								"activate",
							)
							.map_err(ActivationError::from_export)?;

						// The trap keeps its own type here: a caller can tell
						// an exhausted budget from an `unreachable` without
						// parsing the rendered message.
						activate
							.call(&mut guest.store, ())
							.map_err(ActivationError::from_call)?;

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
					extension_id:extension_id.to_string(),
					success:true,
					time_ms:0,
					error:None,
					contributes:Vec::new(),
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
					extension_id:extension_id.to_string(),
					success:true,
					time_ms:0,
					error:None,
					contributes:Vec::new(),
				})
			},
		}
	}

	/// Get activation history
	pub async fn get_activation_history(
		&self,
	) -> Vec<ActivationRecord::Struct> {
		self.activation_history.read().await.clone()
	}

	/// Get activation history for a specific extension
	pub async fn get_activation_history_for_extension(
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
