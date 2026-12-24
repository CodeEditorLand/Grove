//! # WASM::Engine::ModuleLoader::Methods::Runtime: runtime selection and hashing
//!
//! ## Contract
//!
//! - Declares `ComputeHash`, `ExtractModuleInfo` and `RuntimeForOptions`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod ComputeHash;

pub mod ExtractModuleInfo;

pub mod RuntimeForOptions;
