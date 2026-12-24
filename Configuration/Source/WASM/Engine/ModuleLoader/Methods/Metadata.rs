//! # WASM::Engine::ModuleLoader::Methods::Metadata: loaded-module metadata
//!
//! ## Contract
//!
//! - Declares `GetLoadedModules`, `GetModuleByID`, `UnloadModule` and
//!   `runtime`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod GetLoadedModules;

pub mod GetModuleByID;

pub mod UnloadModule;

pub mod Runtime;
