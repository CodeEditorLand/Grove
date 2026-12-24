//! # WASM::Bridge::EventDispatcher::Methods::Dispatch: event dispatch
//!
//! ## Contract
//!
//! - Declares `DispatchEvent` and `DispatchToAll`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod DispatchEvent;

pub mod DispatchToAll;
