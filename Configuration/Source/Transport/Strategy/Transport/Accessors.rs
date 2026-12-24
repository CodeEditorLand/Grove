//! # Transport::Strategy::Transport::Accessors: transport variant accessors
//!
//! ## Contract
//!
//! - Declares `AsgRPC`, `AsIPC` and `AsWASM`: return the matching variant or
//!   `None`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its accessor.

pub mod AsgRPC;

pub mod AsIPC;

pub mod AsWASM;
