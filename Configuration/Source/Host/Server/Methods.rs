//! # Host::Server::Methods: RPC categories of the Grove gRPC host adapter
//!
//! ## Contract
//!
//! - Declares `API`, `Construction`, `Events`, `Loading`, `Mapping`, `Serve`,
//!   `Service` and `WASM`.
//! - Each child owns one category of the adapter; nothing is defined here.
//!
//! ## Limits
//!
//! - Declaration file only.

pub mod API;

pub mod Construction;

pub mod Events;

pub mod Loading;

pub mod Mapping;

pub mod Serve;

pub mod Service;

pub mod WASM;
