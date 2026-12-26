//! # WASM::Engine::Runtime::Contract::WASMConfig::Methods::Configuration: construction and engine settings
//!
//! ## Contract
//!
//! - Declares `ApplyToEngineBuilder`, `FuelAllowance` and `New`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod ApplyToEngineBuilder;

pub mod FuelAllowance;

pub mod New;
