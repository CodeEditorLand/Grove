//! # VSCode::LanguageSurface::LanguageNamespace::Methods::Registration: Registration methods
//!
//! ## Contract
//!
//! - Declares the children `CreateLanguageStatusItem`, `Provider_Wire`,
//!   `Register`, `Register_With_Trigger`, `SetLanguageConfiguration`; each leaf
//!   holds one single-method `impl Struct` or one helper function.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod CreateLanguageStatusItem;

pub mod Provider_Wire;

pub mod Register;

pub mod Register_With_Trigger;

pub mod SetLanguageConfiguration;
