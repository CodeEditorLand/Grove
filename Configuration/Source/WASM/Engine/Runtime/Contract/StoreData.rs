//! # WASM::Engine::Runtime::Contract::StoreData: store-local guest state
//!
//! ## Contract
//!
//! - `Struct`: the resource limiter (`StoreLimits`) and the WASI preview1
//!   context for one guest store.
//!
//! ## Limits
//!
//! - The WASI context exists even when `enable_wasi` is off; the flag only
//!   decides whether the linker exposes the imports that would reach it.

use wasmtime::StoreLimits;
use wasmtime_wasi::p1::WasiP1Ctx;

/// Store-local state for a single guest instance.
///
/// A `Store<T>` carries exactly one `T`, and two pieces of state have to reach
/// it: the resource limiter Wasmtime enforces through `Store::limiter`, and the
/// WASI context that the `wasi_snapshot_preview1` host functions project from.
/// They live in one value: `limits` is the limiter projection target, `wasi` is
/// the WASI one.
pub struct Struct {
	/// Enforced memory, table and instance ceilings for this store.
	pub limits:StoreLimits,

	/// WASI preview1 context for this store.
	///
	/// Built from [`WASMConfig::wasi_capabilities`]: by default no inherited
	/// stdio, no preopened directories, no environment, no arguments and no
	/// sockets, so every WASI capability is denied until a caller grants one
	/// explicitly. The context exists even when `enable_wasi` is off; the
	/// flag only decides whether the linker exposes the imports that would
	/// reach it.
	pub wasi:WasiP1Ctx,
}

/// WASM Runtime - manages WASMtime engine and stores
#[derive(Clone)]
