//! # Host::Runtime::APIBridge::Arguments::Scalar: scalar argument parsers
//!
//! ## Contract
//!
//! - Declares `Arg_Str`, `Arg_Str_Or`, `Arg_URI`, `Arg_Stringish` and
//!   `Arg_Strings`.
//! - `MUST NOT` define a parser in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its parser.

pub mod Arg_Str;

pub mod Arg_Str_Or;

pub mod Arg_Stringish;

pub mod Arg_Strings;

pub mod Arg_URI;
