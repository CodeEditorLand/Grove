//! # Host::Extension::ExtensionManager::Methods::Discovery: extension discovery
//!
//! ## Contract
//!
//! - Declares `DiscoverExtensions`, `DiscoverInPath` and `ParseManifest`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod DiscoverExtensions;

pub mod DiscoverInPath;

pub mod ParseManifest;
