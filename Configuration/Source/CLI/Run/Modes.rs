//! # CLI::Run::Modes: the verb modes
//!
//! ## Contract
//!
//! - Declares `KeepRunning`, `RunBuild`, `RunHost` (with the `grpc` and `wasm`
//!   features on non-wasm32 targets), `RunList`, `RunService`, `RunStandalone`
//!   and `RunValidation`.
//! - `MUST NOT` define a function in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its mode.

pub mod KeepRunning;

pub mod RunBuild;

#[cfg(all(feature = "grpc", feature = "wasm", not(target_arch = "wasm32")))]
pub mod RunHost;

pub mod RunList;

pub mod RunService;

pub mod RunStandalone;

pub mod RunValidation;
