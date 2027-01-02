//! # Host::Server: gRPC host adapter over the Grove extension host
//!
//! ## Contract
//!
//! - `HostServer`: adapter state shared by the tonic services: the live
//!   `ExtensionHost`, the event broadcast channel, per-extension configuration
//!   maps, the loaded WASM module registry and the start instant.
//! - `HostService`: the tonic service value implementing `GroveService` and
//!   `GroveEventStream` over an `Arc<Struct>`.
//! - `Methods::Serve::Fn`: binds the listen address, serves both generated
//!   services, stops on Ctrl+C and shuts the host down.
//! - `MUST` delegate every RPC to real host operations (`ExtensionHost`,
//!   `ExtensionManager`, `APIBridge`, `ModuleLoader`); no RPC reports success
//!   without the host operation succeeding.
//! - Compiled only with the `grpc` and `wasm` features on non-wasm32 targets,
//!   because the generated tonic bindings and the WASM module loader are gated
//!   on those.
//!
//! ## Limits
//!
//! - The adapter is the inbound interface only: it does not implement the VS
//!   Code workbench extension-host protocol (RPC over MessagePort/stdio) and
//!   Mountain does not launch or dial it yet. A `Grove Host` process still
//!   needs a peer implementing `GroveService` for its outbound transport (for
//!   example `--Transport wasm`, which starts connected without an external
//!   peer).
//! - `LoadExtension` stages an in-memory manifest and binary under the system
//!   temporary directory; staged directories are not removed on unload.
//! - Classification: live operational adapter state (`HostServer`), its tonic
//!   service value (`HostService`) and a loaded-module handle (`LoadedModule`,
//!   holding the loader that compiled the module) are operational
//!   stores/mechanisms (broadcast channel, shared maps, module registry,
//!   clock), not Container rows; they are not `Clone` and own their runtime
//!   state.
//!
//! ## Hierarchy
//!
//! - `Methods`: `API`, `Construction`, `Events`, `Loading`, `Mapping`, `Serve`,
//!   `Service`, `WASM`.

pub mod Methods;

#[cfg(test)]
mod Test;

/// A WASM module loaded through `LoadWASMModule`, with the loader that owns
/// its metadata and compiled cache.
pub struct LoadedModule {
	/// Loader that compiled and recorded the module.
	pub(in crate::Host::Server) loader: ModuleLoaderImpl,

	/// Module identifier assigned by the loader.
	pub(in crate::Host::Server) module_id: String,

	/// Exported functions reported by the loader.
	pub(in crate::Host::Server) exported_functions: Vec<String>,
}

/// Shared state of the Grove gRPC host adapter.
pub struct HostServer {
	/// Live extension host every RPC delegates to.
	pub(in crate::Host::Server) host: Arc<ExtensionHostImpl>,

	/// Broadcast channel backing `GroveEventStream.SubscribeEvents`.
	pub(in crate::Host::Server) events:
		tokio::sync::broadcast::Sender<ExtensionEvent>,

	/// Per-extension configuration maps served by `GetConfiguration` and
	/// updated by `UpdateConfiguration`.
	pub(in crate::Host::Server) configuration:
		Arc<RwLock<BBTreeMap<String, BBTreeMap<String, String>>>>,

	/// Modules loaded through `LoadWASMModule`, keyed by extension id (or by
	/// module id when the request carried no extension id).
	pub(in crate::Host::Server) modules:
		Arc<Mutex<BBTreeMap<String, LoadedModule>>>,

	/// When the adapter was constructed.
	pub(in crate::Host::Server) started_at: Hosted::Time::System_Clock::System_Clock,
}

/// Tonic service value implementing `GroveService` and `GroveEventStream`.
pub struct HostService {
	/// Adapter state shared by every RPC handler.
	pub(in crate::Host::Server) server: Arc<HostServer>,
}

use std::sync::Arc;

use tokio::sync::{Mutex, RwLock};
use bbtree::unsync::BBTreeMap;

use crate::{
	Host::Extension::ExtensionHost::ExtensionExtensionHost as ExtensionHostImpl,
	Transport::Channel::gRPCTransport::Generated::ExtensionEvent,
	WASM::Engine::ModuleLoader::EngineModuleLoader as ModuleLoaderImpl,
};
