//! # Transport::Channel::WASMTransport::Methods::Metadata: transport accessors
//!
//! ## Contract
//!
//! - Declares `GetModules`, `GetWASMStats`, `MemoryManager`, `bridge` and
//!   `runtime`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod GetModules;

pub mod GetWASMStats;

pub mod MemoryManager;

pub mod Bridge;

pub mod Runtime;
