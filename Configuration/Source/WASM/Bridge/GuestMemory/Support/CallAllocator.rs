//! # WASM::Bridge::GuestMemory::Support::CallAllocator: guest allocator call
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Allocator>, <Size>) -> Result<u32>`: calls the guest
//!   allocator with `size` and returns its non-negative pointer.
//!
//! ## Limits
//!
//! - Refuses sizes over `MaxTransferBytes` and negative or unsupported
//!   results.

/// Call a guest allocator with `size` and return its non-negative pointer.
pub(in crate::WASM::Bridge::GuestMemory) fn Fn<T:'static>(
	store:&mut impl AsContextMut<Data = T>,

	allocator:&Func,

	size:u32,
) -> Result<u32> {
	if size > MaxTransferBytes {
		return Err(anyhow::anyhow!(
			"guest allocation of {} bytes exceeds the {} byte ceiling",
			size,
			MaxTransferBytes
		));
	}

	let argument = i32::try_from(size).map_err(|_| {
		anyhow::anyhow!("guest allocation size {} exceeds i32", size)
	})?;

	let mut results = [Val::I32(0)];

	allocator.call(store, &[Val::I32(argument)], &mut results).map_err(
		|error| anyhow::anyhow!("guest allocator call failed: {}", error),
	)?;

	match results[0] {
		Val::I32(pointer) if pointer >= 0 => Ok(pointer as u32),

		Val::I32(pointer) => {
			Err(anyhow::anyhow!(
				"guest allocator returned negative pointer {}",
				pointer
			))
		},

		other => {
			Err(anyhow::anyhow!(
				"guest allocator returned unsupported value {:?}",
				other
			))
		},
	}
}

use anyhow::Result;

use wasmtime::{AsContextMut, Func, Val};

use crate::WASM::Bridge::GuestMemory::Constants::MaxTransferBytes::Const as MaxTransferBytes;
