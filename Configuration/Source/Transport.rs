//! # Transport: communication strategies for Grove
//!
//! ## Contract
//!
//! - Declares the category modules `Channel` (`gRPCTransport`, `IPCTransport`,
//!   `WASMTransport` and, under the `websocket` feature, `MistTransport`),
//!   `Factory` (`CreateDefaultTransport`, `CreategRPCTransport`,
//!   `CreateIPCTransport`, `CreateWebSocketTransport`, `CreateWASMTransport`),
//!   `Limit` (`DefaultConnectionTimeoutMilliseconds`,
//!   `DefaultRequestTimeoutMilliseconds`) and `TransportConfig`; keeps
//!   `Strategy` at this level.
//! - `Limit::DefaultConnectionTimeoutMilliseconds::Const: u64 = 5000` and
//!   `Limit::DefaultRequestTimeoutMilliseconds::Const: u64 = 30000`: the
//!   default connect and request timeouts.
//! - `TransportConfig::TransportConfiguration`: timeout, retry and keepalive
//!   settings; `Default` installs the two timeout constants, 3 retries, a 1 s
//!   retry delay and a 30 s keepalive, and each `With*` method sets one field
//!   and returns `self`.
//! - `Factory::CreateDefaultTransport::Fn() -> Strategy::Transport`: the
//!   default gRPC transport.
//! - `Factory::CreategRPCTransport::Fn(Address: &str) ->
//!   Result<Strategy::Transport>`: builds a gRPC transport for `Address`.
//! - `Factory::CreateIPCTransport::Fn() -> Result<Strategy::Transport>`: builds
//!   an IPC transport at the platform default socket or pipe.
//! - `Factory::CreateWebSocketTransport::Fn(Address: &str) ->
//!   Result<Strategy::Transport>` (feature `websocket`): builds an unconnected
//!   Mist transport.
//! - `Factory::CreateWASMTransport::Fn(EnableWASI: bool, MemoryLimitMegabytes:
//!   u64, MaxExecutionTimeMilliseconds: u64) -> Result<Strategy::Transport>`:
//!   async; builds a WASM transport on the ambient reactor.
//! - Refuses a transport construction the child constructor rejects (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not connect any transport it creates; the Mist transport must be
//!   connected with `.connect().await` before use.
//! - Without the `websocket` feature, `Channel::MistTransport` and
//!   `Factory::CreateWebSocketTransport::Fn` do not exist.

pub mod Channel;

pub mod Factory;

pub mod Limit;

pub mod Strategy;

pub mod TransportConfig;

#[cfg(test)]
mod Test;
