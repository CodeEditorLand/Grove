//! # API::VSCode::ExtensionSurface: the extension, environment and facade core
//!
//! ## Contract
//!
//! - Declares the extension-surface children: `Extension`,
//!   `ExtensionNamespace`, `AuthenticationNamespace`, `Environment` and
//!   `VSCodeAPI`.
//! - `MUST NOT` define a facade type in this file; each child owns its
//!   definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its surface
//!   contract and refusals.

pub mod AuthenticationNamespace;

pub mod Environment;

pub mod Extension;

pub mod ExtensionNamespace;

pub mod VSCodeAPI;
