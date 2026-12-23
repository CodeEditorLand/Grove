//! # WASM::GuestMemory: guest linear-memory and allocator helpers
//!
//! ## Contract
//!
//! - `GuestMemoryContext`: the host-side view of a guest instance's exports. It
//!   exposes `ReadBytes`, `WriteBytes` and `Allocate`, plus the composite
//!   helpers `AllocateAndWrite`, `AllocateLengthPrefixedString` and
//!   `ReadLengthPrefixedString`.
//! - `Caller<T>` and `StoreInstance<T>` implement the trait: the former looks
//!   exports up through `Caller::get_export`, the latter through
//!   `Instance::get_memory`/`Instance::get_func` over a `Store<T>`.
//! - `MUST` address guest memory through the guest's exported `memory` (or a
//!   caller-supplied export name) and allocate through the guest's exported
//!   `__grove_alloc` (or a caller-supplied allocator name), so the host never
//!   invents a pointer the guest did not hand out.
//! - A length-prefixed string is `[u32 little-endian byte length][UTF-8 bytes]`
//!   in guest memory; the returned pointer points at the length prefix.
//! - Refuses a missing memory/allocator export, an out-of-bounds access, a
//!   non-UTF-8 string, an allocator result outside `0..=i32::MAX`, and a
//!   transfer larger than `MaxTransferBytes` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The host does not free an allocation it made; a guest that exports
//!   `__grove_free(ptr, size)` can be called by the owner of the transfer to
//!   reclaim it.
//! - `MaxTransferBytes` is a fixed 64 MiB ceiling, independent of the runtime's
//!   configured memory limit.
//! - Strings are UTF-8 only; binary payloads use the byte helpers.

use anyhow::Result;
use wasmtime::{
	AsContext,
	AsContextMut,
	Caller,
	Extern,
	Func,
	Instance,
	Memory,
	Store,
	Val,
};

/// Name of the guest memory export used by default.
pub const DefaultMemoryExport:&str = "memory";

/// Name of the guest allocator export used by default.
pub const DefaultAllocatorExport:&str = "__grove_alloc";

/// Name of the optional guest deallocator export.
pub const DefaultFreeExport:&str = "__grove_free";

/// Maximum number of bytes one guest transfer may move.
pub const MaxTransferBytes:u32 = 64 * 1024 * 1024;

/// Host-side access to a guest instance's memory and allocator exports.
pub trait GuestMemoryContext {
	/// Read `len` bytes at guest offset `ptr`.
	fn ReadBytes(
		&mut self,

		memory_export:&str,

		ptr:u32,

		len:u32,
	) -> Result<Vec<u8>>;

	/// Write `bytes` at guest offset `ptr`.
	fn WriteBytes(
		&mut self,

		memory_export:&str,

		ptr:u32,

		bytes:&[u8],
	) -> Result<()>;

	/// Allocate `size` bytes in the guest and return the guest pointer.
	fn Allocate(&mut self, allocator_export:&str, size:u32) -> Result<u32>;

	/// Allocate guest memory and write `bytes` into it.
	fn AllocateAndWrite(
		&mut self,

		allocator_export:&str,

		memory_export:&str,

		bytes:&[u8],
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

		allocator_export:&str,

		memory_export:&str,

		text:&str,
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

		memory_export:&str,

		ptr:u32,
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

		let start = ptr
			.checked_add(4)
			.ok_or_else(|| anyhow::anyhow!("guest string pointer overflows"))?;

		let bytes = self.ReadBytes(memory_export, start, length)?;

		String::from_utf8(bytes).map_err(|error| {
			anyhow::anyhow!("guest string is not UTF-8: {}", error)
		})
	}
}

impl<'a, T:'static> GuestMemoryContext for Caller<'a, T> {
	fn ReadBytes(
		&mut self,

		memory_export:&str,

		ptr:u32,

		len:u32,
	) -> Result<Vec<u8>> {
		let memory = match self.get_export(memory_export) {
			Some(Extern::Memory(memory)) => memory,

			_ => {
				return Err(anyhow::anyhow!(
					"guest has no exported memory '{}'",
					memory_export
				));
			},
		};

		ReadMemory(&*self, &memory, ptr, len)
	}

	fn WriteBytes(
		&mut self,

		memory_export:&str,

		ptr:u32,

		bytes:&[u8],
	) -> Result<()> {
		let memory = match self.get_export(memory_export) {
			Some(Extern::Memory(memory)) => memory,

			_ => {
				return Err(anyhow::anyhow!(
					"guest has no exported memory '{}'",
					memory_export
				));
			},
		};

		WriteMemory(&mut *self, &memory, ptr, bytes)
	}

	fn Allocate(&mut self, allocator_export:&str, size:u32) -> Result<u32> {
		let allocator = match self.get_export(allocator_export) {
			Some(Extern::Func(func)) => func,

			_ => {
				return Err(anyhow::anyhow!(
					"guest has no exported allocator '{}'",
					allocator_export
				));
			},
		};

		CallAllocator(&mut *self, &allocator, size)
	}
}

/// A `Store` paired with the `Instance` whose exports the host is accessing.
pub struct StoreInstance<'a, T:'static> {
	/// Store owning the guest memory.
	store:&'a mut Store<T>,

	/// Instance whose exports are resolved.
	instance:&'a Instance,
}

impl<'a, T:'static> StoreInstance<'a, T> {
	/// Borrow a store and an instance together for guest-memory access.
	pub fn new(store:&'a mut Store<T>, instance:&'a Instance) -> Self {
		Self { instance, store }
	}
}

impl<'a, T:'static> GuestMemoryContext for StoreInstance<'a, T> {
	fn ReadBytes(
		&mut self,

		memory_export:&str,

		ptr:u32,

		len:u32,
	) -> Result<Vec<u8>> {
		let memory = self
			.instance
			.get_memory(&*self.store, memory_export)
			.ok_or_else(|| {
				anyhow::anyhow!(
					"guest has no exported memory '{}'",
					memory_export
				)
			})?;

		ReadMemory(&*self.store, &memory, ptr, len)
	}

	fn WriteBytes(
		&mut self,

		memory_export:&str,

		ptr:u32,

		bytes:&[u8],
	) -> Result<()> {
		let memory = self
			.instance
			.get_memory(&*self.store, memory_export)
			.ok_or_else(|| {
				anyhow::anyhow!(
					"guest has no exported memory '{}'",
					memory_export
				)
			})?;

		WriteMemory(&mut *self.store, &memory, ptr, bytes)
	}

	fn Allocate(&mut self, allocator_export:&str, size:u32) -> Result<u32> {
		let allocator = self
			.instance
			.get_func(&mut *self.store, allocator_export)
			.ok_or_else(|| {
				anyhow::anyhow!(
					"guest has no exported allocator '{}'",
					allocator_export
				)
			})?;

		CallAllocator(&mut *self.store, &allocator, size)
	}
}

/// Read `len` bytes from `memory` at guest offset `ptr`.
fn ReadMemory<T:'static>(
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

/// Write `bytes` into `memory` at guest offset `ptr`.
fn WriteMemory<T:'static>(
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

/// Call a guest allocator with `size` and return its non-negative pointer.
fn CallAllocator<T:'static>(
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
