//! # WASM::Bridge::GuestMemory::Contract::GuestMemoryContext: guest memory trait
//!
//! ## Contract
//!
//! - `ContractGuestMemoryContext`: exposes `ReadBytes`, `WriteBytes` and
//!   `Allocate`, plus the composite helpers `AllocateAndWrite`,
//!   `AllocateLengthPrefixedString` and `ReadLengthPrefixedString`.
//! - `Caller` and `StoreInstance` implement the trait: the former looks exports
//!   up through `Caller::get_export`, the latter through
//!   `Instance::get_memory`/`Instance::get_func` over a `Store<T>`.
//! - `MUST` address guest memory through the guest's exported `memory` (or a
//!   caller-supplied export name) and allocate through the guest's exported
//!   `__grove_alloc` (or a caller-supplied allocator name).
//!
//! ## Limits
//!
//! - The host does not free an allocation it made.

pub mod Caller;

pub mod StoreInstance;

/// Host-side access to a guest instance's memory and allocator exports.
pub trait ContractGuestMemoryContext {
	/// Read `len` bytes at guest offset `ptr`.
	fn ReadBytes(
		&mut self,

		memory_export: &str,

		ptr: u32,

		len: u32,
	) -> Result<Vec<u8>>;

	/// Write `bytes` at guest offset `ptr`.
	fn WriteBytes(
		&mut self,

		memory_export: &str,

		ptr: u32,

		bytes: &[u8],
	) -> Result<()>;

	/// Allocate `size` bytes in the guest and return the guest pointer.
	fn Allocate(&mut self, allocator_export: &str, size: u32) -> Result<u32>;

	/// Allocate guest memory and write `bytes` into it.
	fn AllocateAndWrite(
		&mut self,

		allocator_export: &str,

		memory_export: &str,

		bytes: &[u8],
	) -> Result<u32> {
		let size = u32::try_from(bytes.len()).map_err(|_| {
			anyhow::anyhow!(
				"guest transfer of {} bytes exceeds the u32 ABI",
				bytes.len()
			)
		})?;

		if size > MaxTransferBytes {
			return Err(anyhow::anyhow!(
				"guest transfer of {} bytes exceeds the {} byte ceiling",
				size,
				MaxTransferBytes
			));
		}

		let ptr = self.Allocate(allocator_export, size)?;

		self.WriteBytes(memory_export, ptr, bytes)?;

		Ok(ptr)
	}

	/// Allocate a length-prefixed UTF-8 string in guest memory.
	fn AllocateLengthPrefixedString(
		&mut self,

		allocator_export: &str,

		memory_export: &str,

		text: &str,
	) -> Result<u32> {
		let bytes = text.as_bytes();

		let length = u32::try_from(bytes.len()).map_err(|_| {
			anyhow::anyhow!(
				"string of {} bytes exceeds the u32 ABI",
				bytes.len()
			)
		})?;

		let total = length.checked_add(4).ok_or_else(|| {
			anyhow::anyhow!("string length overflows the guest buffer size")
		})?;

		if total > MaxTransferBytes {
			return Err(anyhow::anyhow!(
				"string of {} bytes exceeds the {} byte ceiling",
				length,
				MaxTransferBytes
			));
		}

		let mut buffer = Vec::with_capacity(total as usize);

		buffer.extend_from_slice(&length.to_le_bytes());

		buffer.extend_from_slice(bytes);

		self.AllocateAndWrite(allocator_export, memory_export, &buffer)
	}

	/// Read a length-prefixed UTF-8 string from guest memory.
	fn ReadLengthPrefixedString(
		&mut self,

		memory_export: &str,

		ptr: u32,
	) -> Result<String> {
		let header = self.ReadBytes(memory_export, ptr, 4)?;

		let length =
			u32::from_le_bytes([header[0], header[1], header[2], header[3]]);

		if length > MaxTransferBytes {
			return Err(anyhow::anyhow!(
				"guest string length {} exceeds the {} byte ceiling",
				length,
				MaxTransferBytes
			));
		}

		String::from_utf8(self.ReadBytes(
			memory_export,
			ptr.checked_add(4).ok_or_else(|| {
				anyhow::anyhow!("guest string pointer overflows")
			})?,
			length,
		)?)
		.map_err(|error| {
			anyhow::anyhow!("guest string is not UTF-8: {}", error)
		})
	}
}

use anyhow::Result;

use crate::WASM::Bridge::GuestMemory::Constants::MaxTransferBytes::Const as MaxTransferBytes;
