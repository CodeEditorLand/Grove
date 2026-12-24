//! # WASM::Bridge::EventDispatcher::Methods::Construction: dispatcher constructors
//!
//! ## Contract
//!
//! - Declares `New` and `WithExports`.
//! - `MUST NOT` define a constructor in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its constructor.

pub mod New;

pub mod WithExports;
