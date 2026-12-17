//! # Host: the extension host
//!
//! ## What this is
//!
//! Schema index for the host: it declares the modules that make up the
//! extension host and holds no definition of its own. The configuration, the
//! activation ceiling and the activation result each live in their own file.
//!
//! ## What it refuses
//!
//! - A definition at the index: every item this module once held has a file of
//!   its own, so the index cannot drift into being a second home for any of
//!   them.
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
mod Tests;
