//! # WASM::Bridge::EventDispatcher::Methods::Provider: provider callbacks
//!
//! ## Contract
//!
//! - Declares `CallGuest` and `CallProvider`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod CallGuest;

pub mod CallProvider;
