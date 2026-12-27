//! # Transport::Factory: the transport constructors
//!
//! ## Contract
//!
//! - Declares the factory children: `CreateDefaultTransport`,
//!   `CreategRPCTransport`, `CreateIPCTransport`, `CreateWebSocketTransport`
//!   and `CreateWASMTransport`.
//! - `MUST NOT` define a function in this file; each child owns its contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract.

pub mod CreateDefaultTransport;

pub mod CreategRPCTransport;

pub mod CreateIPCTransport;

pub mod CreateWebSocketTransport;

pub mod CreateWASMTransport;
