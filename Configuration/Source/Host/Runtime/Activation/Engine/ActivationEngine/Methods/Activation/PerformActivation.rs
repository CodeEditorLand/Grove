//! # Host::Runtime::Activation::Engine::ActivationEngine::Methods::Activation::PerformActivation: Perform actual activation - dispatches by extension type
//!
//! ## Contract
//!
//! - Perform actual activation - dispatches by extension type.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl EngineActivationEngine {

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
	pub(in crate::Host::Runtime::Activation::Engine::ActivationEngine) async fn PerformActivation(
		&self,

		extension_id:&str,

		_context:&ActivationContext::EngineActivationContext,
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

		match extension_info.Body.extension_type {
			ExtensionType::WASM => {
				// The loader reads, validates and compiles on a blocking
				// thread and hands back the compiled `Module`, so no cranelift
				// work runs on a reactor worker and the bytes are compiled
				// once per activation instead of once here and once below.
				let compiled = self
					.module_loader
					.LoadFromFile(&extension_info.Body.entry_point)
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
				let called = Hosted::Execution::Spawn::Blocking(
					Hosted::Execution::Lane::ExecutionLane::Background,

					move || -> Result<bool, ActivationError> {
						let _permit = permit;

						let mut guest =
							loader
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
}

use std::sync::Arc;

use anyhow::{Context, Result};

use tokio::sync::{RwLock, Semaphore};

use crate::{
	Host::{
		Configuration::Config::ConfigurationConfiguration as HostConfig,
		Extension::ExtensionManager::{
			Contract::{
				ExtensionState::ContractExtensionState as ExtensionState,
				ExtensionType::ContractExtensionType as ExtensionType,
			},
			ExtensionExtensionManager as ExtensionManagerImpl,
		},
		Runtime::Activation::{
			Contract::{
				ActivationError::ContractActivationError as ActivationError,
				Result::ActivationResult,
			},
			Engine::{
				ActivationContext,
				ActivationEngine::EngineActivationEngine,
				ActivationHandler,
				WildMatch,
			},
			Event::{ActivationEvent, ActivationRecord},
		},
	},
	WASM::{
		Bridge::EventDispatcher::{
			EventDispatchResult::EventDispatcherEventDispatchResult as EventDispatchResult,
			BridgeEventDispatcher as GuestEventDispatcher,
		},
		Engine::ModuleLoader::EngineModuleLoader as ModuleLoaderImpl,
	},
	dev_log,
};
