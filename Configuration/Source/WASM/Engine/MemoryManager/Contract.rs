//! # WASM::Engine::MemoryManager::Contract: limits, allocation and stats types
//!
//! ## Contract
//!
//! - Declares `MemoryAllocation`, `MemoryLimits` and `MemoryStats`.
//! - `MUST NOT` define a type in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type.

pub mod MemoryAllocation;

pub mod MemoryLimits;

pub mod MemoryStats;
