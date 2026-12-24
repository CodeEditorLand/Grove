//! # WASM::Bridge::EventDispatcher::Methods::Registry: guest registry
//!
//! ## Contract
//!
//! - Declares `Guest`, `RegisterGuest`, `RegisteredExtensions` and
//!   `UnregisterGuest`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Guest;

pub mod RegisterGuest;

pub mod RegisteredExtensions;

pub mod UnregisterGuest;
