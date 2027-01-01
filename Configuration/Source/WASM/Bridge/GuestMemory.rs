//! # WASM::Bridge::GuestMemory: guest linear-memory and allocator helpers
//!
//! ## Contract
//!
//! - `Contract::GuestMemoryContext::ContractGuestMemoryContext`: the host-side
//!   view of a guest instance's exports. It exposes `ReadBytes`, `WriteBytes`
//!   and `Allocate`, plus the composite helpers `AllocateAndWrite`,
//!   `AllocateLengthPrefixedString` and `ReadLengthPrefixedString`.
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
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Constants`: `DefaultMemoryExport`, `DefaultAllocatorExport`,
//!   `DefaultFreeExport`, `MaxTransferBytes`.
//! - `Contract`: `GuestMemoryContext` and its `Caller`/`StoreInstance` impls.
//! - `Store`: `StoreInstance` and its constructor.
//! - `Support`: `ReadMemory`, `WriteMemory`, `CallAllocator`.

pub mod Constants;

pub mod Contract;

pub mod Store;

pub mod Support;
