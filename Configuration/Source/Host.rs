//! # Host: the extension host
//!
//! ## Contract
//!
//! - Schema index: declares the category modules `Configuration` (`Config`,
//!   `Concurrency`), `Extension` (`ExtensionHost`, `ExtensionManager`) and
//!   `Runtime` (`Activation`, `APIBridge`, `Lifecycle`); holds no definition of
//!   its own.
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

#[cfg(test)]
mod Test;
