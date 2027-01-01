//! # WASM::Bridge::HostBridge::Codec::UnmarshalStringFromGuest: read a guest string
//!
//! ## Contract
//!
//! - `Fn(value, context) -> Result<String>`: reads a length-prefixed guest
//!   string from an `I32` return value.
//!
//! ## Limits
//!
//! - Returns an error when the value is not `I32`, the read fails, or the bytes
//!   are not UTF-8.

/// Read a length-prefixed guest string from an `I32` return value.
///
/// # Errors
///
/// Returns an error when the value is not `I32`, the guest memory read fails,
/// or the bytes are not UTF-8.
pub fn Fn<C: GuestMemoryContext>(
	value: wasmtime::Val,

	context: &mut C,
) -> Result<String> {
	match value {
		wasmtime::Val::I32(pointer) if pointer >= 0 => {
			context
				.ReadLengthPrefixedString(DefaultMemoryExport, pointer as u32)
		},

		other => {
			Err(anyhow::anyhow!("Unsupported string return value {:?}", other))
		},
	}
}

use anyhow::Result;

use crate::WASM::Bridge::GuestMemory::{
	Constants::{
		DefaultAllocatorExport::Const as DefaultAllocatorExport,
		DefaultMemoryExport::Const as DefaultMemoryExport,
	},
	Contract::GuestMemoryContext::ContractGuestMemoryContext as GuestMemoryContext,
};
