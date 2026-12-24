//! # Host::Extension::ExtensionManager::Methods::Parsing: manifest extraction helpers
//!
//! ## Contract
//!
//! - Declares `DetermineExtensionType`, `ExtractActivationEvents`,
//!   `ExtractCapabilities`, `ExtractDependencies` and `ExtractExtensionID`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod DetermineExtensionType;

pub mod ExtractActivationEvents;

pub mod ExtractCapabilities;

pub mod ExtractDependencies;

pub mod ExtractExtensionID;
