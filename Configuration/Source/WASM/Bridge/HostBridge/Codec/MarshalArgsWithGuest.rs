//! # WASM::Bridge::HostBridge::Codec::MarshalArgsWithGuest: marshal with guest memory
//!
//! ## Contract
//!
//! - `Fn(args, context) -> Result<Vec<wasmtime::Val>>`: maps one JSON argument
//!   to one `Val`; strings, arrays and objects become `I32` pointers to `[u32
//!   LE length][bytes]` in guest memory allocated through `__grove_alloc`.
//!
//! ## Limits
//!
//! - The guest owns the returned buffer; it may reclaim it with its own free
//!   routine.

/// Marshal arguments for a WASM call, allocating strings and structured
/// values in guest memory.
///
/// Each argument becomes one `wasmtime::Val`:
///
/// - JSON `null` becomes `I32(0)`.
/// - JSON booleans become `I32(0)`/`I32(1)`.
/// - JSON integers become `I32` (truncating), JSON floats become `F64` raw
///   bits, matching [`MarshalArgs`].
/// - JSON strings, arrays and objects are serialized to UTF-8 and written to
///   guest memory as `[u32 little-endian length][bytes]` through the guest's
///   `__grove_alloc` allocator export; the argument becomes an `I32` pointer to
///   that buffer.
///
/// # Errors
///
/// Returns an error when an argument is not valid JSON, the guest has no
/// allocator/memory export, the allocation fails, or the transfer exceeds
/// `GuestMemory::MaxTransferBytes`.
pub fn Fn<C:GuestMemoryContext>(
	args:Vec<Bytes>,

	context:&mut C,
) -> Result<Vec<wasmtime::Val>> {

	args.iter()
		.map(|bytes| {
			match {
				let Eliminated:serde_json::Value =
					serde_json::from_slice(bytes)?;

				Eliminated
			} {
				serde_json::Value::Null => Ok(wasmtime::Val::I32(0)),

				serde_json::Value::Bool(B) => {
					Ok(wasmtime::Val::I32(if B { 1 } else { 0 }))
				},

				serde_json::Value::Number(n) => {
					match n.as_i64() {
						Some(i) => Ok(wasmtime::Val::I32(i as i32)),

						None => {
							match n.as_f64() {
								Some(f) => Ok(wasmtime::Val::F64(f.to_bits())),

								None => {
									Err(anyhow::anyhow!("Invalid number value"))
								},
							}
						},
					}
				},

				serde_json::Value::String(text) => {
					Ok(wasmtime::Val::I32(
						context.AllocateLengthPrefixedString(
							DefaultAllocatorExport,

							DefaultMemoryExport,

							&text,
						)? as i32,
					))
				},

				other => {
					let text = serde_json::to_string(&other)?;

					Ok(wasmtime::Val::I32(
						context.AllocateLengthPrefixedString(
							DefaultAllocatorExport,

							DefaultMemoryExport,

							&text,
						)? as i32,
					))
				},
			}
		})
		.collect()
}

use anyhow::Result;

use bytes::Bytes;

use crate::WASM::Bridge::GuestMemory::{
	Constants::{
		DefaultAllocatorExport::Const as DefaultAllocatorExport,
		DefaultMemoryExport::Const as DefaultMemoryExport,
	},
	Contract::GuestMemoryContext::ContractGuestMemoryContext as GuestMemoryContext,
};
