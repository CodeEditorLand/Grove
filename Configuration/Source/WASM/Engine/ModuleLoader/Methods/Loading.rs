//! # WASM::Engine::ModuleLoader::Methods::Loading: module loading
//!
//! ## Contract
//!
//! - Declares `FinishLoad`, `LoadFromFile`, `LoadFromFileWithOptions`,
//!   `LoadFromMemory`, `LoadFromMemoryWithOptions`, `LoadFromURL` and
//!   `Load_With_Options`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its method.

pub mod FinishLoad;

pub mod LoadFromFile;

pub mod LoadFromFileWithOptions;

pub mod LoadFromMemory;

pub mod LoadFromMemoryWithOptions;

pub mod LoadFromURL;

pub mod Load_With_Options;
