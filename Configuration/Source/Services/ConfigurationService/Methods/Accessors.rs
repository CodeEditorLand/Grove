//! # Services::ConfigurationService::Methods::Accessors: configuration readers
//!
//! ## Contract
//!
//! - Declares `Get`, `GetAll`, `GetAllInScope`, `GetConfigPaths` and
//!   `GetWithDefault`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod Get;

pub mod GetAll;

pub mod GetAllInScope;

pub mod GetConfigPaths;

pub mod GetWithDefault;
