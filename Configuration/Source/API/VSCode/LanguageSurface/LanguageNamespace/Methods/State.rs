//! # VSCode::LanguageSurface::LanguageNamespace::Methods::State: State methods
//!
//! ## Contract
//!
//! - Declares the children `ActiveRegistrationCount`; each leaf holds one
//!   single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod ActiveRegistrationCount;
