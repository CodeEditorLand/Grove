//! # VSCode::LanguageSurface::LanguageNamespace::Methods: LanguageNamespace methods by category
//!
//! ## Contract
//!
//! - Declares the children `Construction`, `Diagnostics`, `Languages`,
//!   `Providers`, `Registration`, `State`; each leaf holds one single-method
//!   `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod Construction;

pub mod Diagnostics;

pub mod Languages;

pub mod Providers;

pub mod Registration;

pub mod State;
