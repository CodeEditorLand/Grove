//! # Transport::Strategy::Transport::Operations: send operations
//!
//! ## Contract
//!
//! - Declares `Send` and `SendNoResponse`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Send;

pub mod SendNoResponse;
