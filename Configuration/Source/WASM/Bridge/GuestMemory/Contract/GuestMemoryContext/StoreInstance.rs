//! # WASM::Bridge::GuestMemory::Contract::GuestMemoryContext::StoreInstance: store impl
//!
//! ## Contract
//!
//! - Implements `GuestMemoryContext::ContractGuestMemoryContext` for
//!   `StoreInstance<'a, T>` by resolving exports through
//!   `Instance::get_memory`/`Instance::get_func` over a `Store<T>`.
//!
//! ## Limits
//!
//! - Missing memory or allocator exports are refused.

impl<'a, T: 'static> ContractGuestMemoryContext for StoreInstance<'a, T> {
	fn ReadBytes(
		&mut self,

		memory_export: &str,

		ptr: u32,

		len: u32,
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

		memory_export: &str,

		ptr: u32,

		bytes: &[u8],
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

	fn Allocate(&mut self, allocator_export: &str, size: u32) -> Result<u32> {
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

use anyhow::Result;

use super::ContractGuestMemoryContext;
use crate::WASM::Bridge::GuestMemory::{
	Store::StoreInstance::StoreStoreInstance as StoreInstance,
	Support::{
		CallAllocator::Fn as CallAllocator,
		ReadMemory::Fn as ReadMemory,
		WriteMemory::Fn as WriteMemory,
	},
};
