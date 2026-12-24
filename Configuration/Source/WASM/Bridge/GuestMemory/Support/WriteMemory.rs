//! # WASM::Bridge::GuestMemory::Support::WriteMemory: guest memory write
//!
//! ## Contract
//!
//! - `Fn(<Store>, <Memory>, <Ptr>, <Bytes>) -> Result<()>`: writes `bytes` at
//!   guest offset `ptr`, refusing transfers over `MaxTransferBytes`.
//!
//! ## Limits
//!
//! - Write errors are wrapped as `anyhow::Error`.

use anyhow::Result;

use wasmtime::{AsContextMut, Memory};

use crate::WASM::Bridge::GuestMemory::Constants::MaxTransferBytes::Const as MaxTransferBytes;

/// Write `bytes` into `memory` at guest offset `ptr`.
pub(in crate::WASM::Bridge::GuestMemory) fn Fn<T:'static>(
	store:&mut impl AsContextMut<Data = T>,

	memory:&Memory,

	ptr:u32,

	bytes:&[u8],
) -> Result<()> {
	let length = u32::try_from(bytes.len()).map_err(|_| {
		anyhow::anyhow!(
			"guest write of {} bytes exceeds the u32 ABI",
			bytes.len()
		)
	})?;

	if length > MaxTransferBytes {
		return Err(anyhow::anyhow!(
			"guest write of {} bytes exceeds the {} byte ceiling",
			length,
			MaxTransferBytes
		));
	}

	let offset = usize::try_from(ptr).map_err(|_| {
		anyhow::anyhow!("guest pointer {} is not addressable", ptr)
	})?;

	memory.write(store, offset, bytes).map_err(|error| {
		anyhow::anyhow!(
			"guest memory write at {}..{} failed: {}",
			ptr,
			ptr.saturating_add(length),
			error
		)
	})
}
