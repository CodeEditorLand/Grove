//! # WASM::Engine::MemoryManager::Methods::Accounting: allocation accounting
//!
//! ## Contract
//!
//! - Declares `AllocateMemory`, `CanAllocate`, `DeallocateAllForInstance`,
//!   `DeallocateMemory`, `GetAllocationsForInstance`, `GrowMemory`,
//!   `ReserveInitialMemory` and `reset`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod AllocateMemory;

pub mod CanAllocate;

pub mod DeallocateAllForInstance;

pub mod DeallocateMemory;

pub mod GetAllocationsForInstance;

pub mod GrowMemory;

pub mod ReserveInitialMemory;

pub mod Reset;
