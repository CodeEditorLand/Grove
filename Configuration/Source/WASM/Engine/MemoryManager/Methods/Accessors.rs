//! # WASM::Engine::MemoryManager::Methods::Accessors: limits and usage accessors
//!
//! ## Contract
//!
//! - Declares `CurrentUsageBytes`, `CurrentUsageMB`, `IsExceeded`,
//!   `PeakUsageBytes`, `PeakUsageMB`, `UsagePercentage`, `limits` and `stats`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod CurrentUsageBytes;

pub mod CurrentUsageMB;

pub mod IsExceeded;

pub mod PeakUsageBytes;

pub mod PeakUsageMB;

pub mod Stats;

pub mod UsagePercentage;

pub mod Limits;
