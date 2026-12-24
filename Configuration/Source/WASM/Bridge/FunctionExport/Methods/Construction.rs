//! # WASM::Bridge::FunctionExport::Methods::Construction: export manager constructors
//!
//! ## Contract
//!
//! - Declares `New` and `WithConfig`.
//! - `MUST NOT` define a constructor in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its constructor.

pub mod New;

pub mod WithConfig;
