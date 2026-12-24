//! # WASM::Engine::Runtime::Methods::Construction: runtime constructors
//!
//! ## Contract
//!
//! - Declares `New` and `NewWithLimits`.
//! - `MUST NOT` define a constructor in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its constructor.

pub mod New;

pub mod NewWithLimits;
