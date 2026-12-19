//! # Host: the extension host
//!
//! ## Contract
//!
//! - Schema index: declares the child modules `Activation`, `APIBridge`,
//!   `Config`, `Concurrency`, `ExtensionHost`, `ExtensionManager` and
//!   `Lifecycle`; holds no definition of its own.
//! - `MUST NOT` hold a definition at the index: every item lives in a child
//!   module with its own file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own
//!   configuration, activation and lifecycle behaviour.
//!
//! Schema index: `Host` declares its child modules.

pub mod Activation;

pub mod APIBridge;

pub mod Config;

pub mod Concurrency;

pub mod ExtensionHost;

pub mod ExtensionManager;

pub mod Lifecycle;

#[cfg(test)]
mod Test;
