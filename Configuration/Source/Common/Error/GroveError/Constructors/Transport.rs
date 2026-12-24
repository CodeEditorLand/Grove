//! # Common::Error::GroveError::Constructors::Transport: transport error constructors
//!
//! ## Contract
//!
//! - Declares `CreateConnectionError`, `CreateTransportError` and
//!   `CreateWASMRuntimeError`.
//! - `MUST NOT` define a constructor in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its constructor.

pub mod CreateConnectionError;

pub mod CreateTransportError;

pub mod CreateWASMRuntimeError;
