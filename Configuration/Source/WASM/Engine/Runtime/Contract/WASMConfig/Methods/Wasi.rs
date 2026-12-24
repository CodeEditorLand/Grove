//! # WASM::Engine::Runtime::Contract::WASMConfig::Methods::Wasi: WASI grant builders
//!
//! ## Contract
//!
//! - Declares `AllowWasiNetwork`, `GrantWasiArg`, `GrantWasiDir`,
//!   `GrantWasiEnv`, `InheritWasiArgs`, `InheritWasiEnv` and
//!   `InheritWasiStdio`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod AllowWasiNetwork;

pub mod GrantWasiArg;

pub mod GrantWasiDir;

pub mod GrantWasiEnv;

pub mod InheritWasiArgs;

pub mod InheritWasiEnv;

pub mod InheritWasiStdio;
