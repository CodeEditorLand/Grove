//! # WASM::Bridge::GuestMemory::Support::ReadMemory: guest memory read
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Memory>, <Ptr>, <Len>) -> Result<Vec<u8>>`: reads `len`
//!   bytes at guest offset `ptr`, refusing transfers over `MaxTransferBytes`.
//!
//! ## Limits
//!
//! - Read errors are wrapped as `anyhow::Error`.

use anyhow::Result;

use wasmtime::{AsContext, Memory};

use crate::WASM::Bridge::GuestMemory::Constants::MaxTransferBytes::Const as MaxTransferBytes;

/// Read `len` bytes from `memory` at guest offset `ptr`.
pub(in crate::WASM::Bridge::GuestMemory) fn Fn<T:'static>(
	store:&impl AsContext<Data = T>,

	memory:&Memory,

	ptr:u32,

	len:u32,
) -> Result<Vec<u8>> {
	if len > MaxTransferBytes {
		return Err(anyhow::anyhow!(
			"guest read of {} bytes exceeds the {} byte ceiling",
			len,
			MaxTransferBytes
		));
	}

	let offset = usize::try_from(ptr).map_err(|_| {
		anyhow::anyhow!("guest pointer {} is not addressable", ptr)
	})?;

	let length = usize::try_from(len).map_err(|_| {
		anyhow::anyhow!("guest length {} is not addressable", len)
	})?;

	let mut buffer = vec![0u8; length];

	memory.read(store, offset, &mut buffer).map_err(|error| {
		anyhow::anyhow!(
			"guest memory read at {}..{} failed: {}",
			ptr,
			ptr.saturating_add(len),
			error
		)
	})?;

	Ok(buffer)
}
