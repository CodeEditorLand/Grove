//! # WASM::Engine::Runtime::Contract::WASMConfig::Methods: config methods by category
//!
//! ## Contract
//!
//! - Declares `Configuration` (`New`, `ApplyToEngineBuilder`) and `Wasi`
//!   (`GrantWasiDir`, `GrantWasiEnv`, `GrantWasiArg`, `InheritWasiEnv`,
//!   `InheritWasiArgs`, `InheritWasiStdio`, `AllowWasiNetwork`).
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Configuration;

pub mod Wasi;
