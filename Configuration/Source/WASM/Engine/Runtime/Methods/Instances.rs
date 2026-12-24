//! # WASM::Engine::Runtime::Methods::Instances: instance registry and shutdown
//!
//! ## Contract
//!
//! - Declares `InstanceCount`, `RegisterInstance`, `UnregisterInstance` and
//!   `shutdown`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod InstanceCount;

pub mod RegisterInstance;

pub mod UnregisterInstance;

pub mod Shutdown;
