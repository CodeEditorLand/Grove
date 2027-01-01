//! # Transport::Channel::WASMTransport::Contract::ModuleInstance: instantiated module
//!
//! ## Contract
//!
//! - `ContractModuleInstance`: the store that owns the instance and the
//!   instantiated module.
//! - `Debug` prints `ModuleInstance { .. }` without the store or instance.
//!
//! ## Limits
//!
//! - No accessors; callers use the public fields directly.

pub mod Debug;

/// One instantiated WASM module: the store that owns it and the instance.
pub struct ContractModuleInstance {
	/// Store holding the instance's memory, limits and WASI context.
	pub store: wasmtime::Store<StoreData>,

	/// The instantiated module.
	pub instance: wasmtime::Instance,
}

use wasmtime::Store;

use crate::WASM::Engine::Runtime::Contract::StoreData::ContractStoreData as StoreData;
