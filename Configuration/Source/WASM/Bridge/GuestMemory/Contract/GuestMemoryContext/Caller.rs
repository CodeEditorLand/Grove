//! # WASM::Bridge::GuestMemory::Contract::GuestMemoryContext::Caller: Caller impl
//!
//! ## Contract
//!
//! - Implements `GuestMemoryContext::ContractGuestMemoryContext` for
//!   `wasmtime::Caller<'a, T>` by resolving exports through
//!   `Caller::get_export`.
//!
//! ## Limits
//!
//! - Missing memory or allocator exports are refused.

impl<'a, T: 'static> ContractGuestMemoryContext for Caller<'a, T> {
	fn ReadBytes(
		&mut self,

		memory_export: &str,

		ptr: u32,

		len: u32,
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

		memory_export: &str,

		ptr: u32,

		bytes: &[u8],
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

	fn Allocate(&mut self, allocator_export: &str, size: u32) -> Result<u32> {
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

use anyhow::Result;
use wasmtime::{AsContext, AsContextMut, Caller, Extern};

use super::ContractGuestMemoryContext;
use crate::WASM::Bridge::GuestMemory::Support::{
	CallAllocator::Fn as CallAllocator,
	ReadMemory::Fn as ReadMemory,
	WriteMemory::Fn as WriteMemory,
};
