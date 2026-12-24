//! # WASM::Bridge::HostBridge::Methods::Construction: host bridge constructors
//!
//! ## Contract
//!
//! - Declares `New`: creates a bridge with unbounded channels and empty
//!   registries.
//! - `MUST NOT` define a constructor in this file; the child owns it.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns its constructor.

pub mod New;
