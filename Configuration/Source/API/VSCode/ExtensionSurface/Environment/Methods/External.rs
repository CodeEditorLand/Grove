//! # VSCode::ExtensionSurface::Environment::Methods::External: External methods
//!
//! ## Contract
//!
//! - Declares the children `AsExternalURI`, `OpenExternal`; each leaf holds one
//!   single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod AsExternalURI;

pub mod OpenExternal;
