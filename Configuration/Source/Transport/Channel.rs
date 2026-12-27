//! # Transport::Channel: the concrete transport channels
//!
//! ## Contract
//!
//! - Declares the channel children: `gRPCTransport` (feature `grpc`),
//!   `IPCTransport`, `WASMTransport` (feature `wasm`) and `MistTransport`
//!   (feature `websocket`).
//! - `MUST NOT` define an item in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

#[cfg(feature = "grpc")]
pub mod gRPCTransport;

pub mod IPCTransport;

#[cfg(feature = "websocket")]
pub mod MistTransport;

#[cfg(feature = "wasm")]
pub mod WASMTransport;
