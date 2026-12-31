//! # Binary::Build::RuntimeBuild: runtime construction
//!
//! ## Contract
//!
//! - `Struct::BuildHost(<Transport>, <Runtime>, <HostConfig>) ->
//!   Result<ExtensionHostImpl>`: builds an extension host over the supplied
//!   live WASM runtime and adds the context `"Failed to build extension host"`.
//! - `Struct::BuildHostWithDefaults(<Transport>, <Wasi>, <MemoryMb>,
//!   <ExecutionMs>) -> Result<ExtensionHostImpl>`: builds a `WASMConfig`,
//!   creates a `WASMRuntime` and delegates to `BuildHost` with a default
//!   `HostConfig`.
//! - `Struct::BuildMinimalHost(<Transport>) -> Result<ExtensionHostImpl>`:
//!   builds a host with at most 10 extensions, lazy activation and a 64 MB / 10
//!   s non-WASI runtime.
//! - `Struct::ValidateConfig(<HostConfig>) -> Result<()>`: returns an error
//!   when `max_extensions` is `0`.
//! - Refuses a failed host construction or runtime creation when the call
//!   returns `Err` (mechanism: `Result` with `anyhow` context).
//!
//! ## Limits
//! - Classification: unit marker/namespace for the runtime build methods
//!   (operational mechanism), not a Container row.
//!
//! - `ValidateConfig` checks only `max_extensions`; execution time is enforced
//!   by the WASM runtime, not the host.
//! - Does not clean up a partially created runtime if host construction fails.

pub mod BuildHost;

pub mod BuildHostWithDefaults;

pub mod BuildMinimalHost;

pub mod Default;

pub mod ValidateConfig;

#[cfg(test)]
mod Test;

/// Runtime build utilities
pub struct BuildRuntimeBuild;
