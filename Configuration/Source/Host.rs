//! # Host: the extension host
//!
//! ## Contract
//!
//! - Schema index: declares the category modules `Configuration` (`Config`,
//!   `Concurrency`), `Extension` (`ExtensionHost`, `ExtensionManager`),
//!   `Runtime` (`Activation`, `APIBridge`, `Lifecycle`) and, with the `grpc`
//!   and `wasm` features on non-wasm32 targets, `Server` (the tonic
//!   `GroveService` + `GroveEventStream` adapter); holds no definition of its
//!   own.
//! - `MUST NOT` hold a definition at the index: every item lives in a child
//!   module with its own file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own
//!   configuration, activation and lifecycle behaviour.
//!
//! Schema index: `Host` declares its category modules.

pub mod Configuration;

pub mod Extension;

pub mod Runtime;

#[cfg(all(feature = "grpc", feature = "wasm", not(target_arch = "wasm32")))]
pub mod Server;

#[cfg(test)]
mod Test;
