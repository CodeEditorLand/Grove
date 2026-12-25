//! # Types::File: file creation parameters and options
//!
//! ## Contract
//!
//! - Declares the file children: `CreateFileOptions`, `CreateFileParams` and
//!   `FileCreate`.
//! - `MUST NOT` define a type in this file; each child owns its type's
//!   contract.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its type's
//!   contract.

pub mod CreateFileOptions;

pub mod CreateFileParams;

pub mod FileCreate;
