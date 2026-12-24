//! # Common::Error::GroveError::Constructors: error constructors
//!
//! ## Contract
//!
//! - Declares `Api`, `Extension` and `Transport`: the `Create*` constructors
//!   and `timeout(<Operation>, <TimeoutMs>)`, grouped by error family.
//! - `MUST NOT` define a constructor in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its constructor.

pub mod Api;

pub mod Extension;

pub mod Transport;
