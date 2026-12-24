//! # Host::Runtime::APIBridge::Arguments::Bytes: byte argument parsers
//!
//! ## Contract
//!
//! - Declares `Arg_Bytes` and `ParseBytes`.
//! - `MUST NOT` define a parser in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its parser.

pub mod Arg_Bytes;

pub mod ParseBytes;
