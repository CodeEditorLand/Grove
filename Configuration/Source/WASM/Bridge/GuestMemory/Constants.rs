//! # WASM::Bridge::GuestMemory::Constants: guest memory and allocator export names
//!
//! ## Contract
//!
//! - `DefaultMemoryExport::Const`: default guest memory export name (`memory`).
//! - `DefaultAllocatorExport::Const`: default guest allocator export name
//!   (`__grove_alloc`).
//! - `DefaultFreeExport::Const`: optional guest deallocator export name
//!   (`__grove_free`).
//! - `MaxTransferBytes::Const`: fixed 64 MiB ceiling for one guest transfer.
//!
//! ## Limits
//!
//! - `MaxTransferBytes` is independent of the runtime's configured memory
//!   limit.

pub mod DefaultAllocatorExport;

pub mod DefaultFreeExport;

pub mod DefaultMemoryExport;

pub mod MaxTransferBytes;
