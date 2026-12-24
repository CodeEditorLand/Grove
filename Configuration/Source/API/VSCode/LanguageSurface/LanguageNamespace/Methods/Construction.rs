//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Construction: Construction methods
//!
//! ## Contract
//!
//! - Declares the children `New`, `NewWithTransport`; each leaf holds one
//!   single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod New;

pub mod NewWithTransport;
