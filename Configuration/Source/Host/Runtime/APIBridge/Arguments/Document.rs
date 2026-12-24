//! # Host::Runtime::APIBridge::Arguments::Document: document and selector parsers
//!
//! ## Contract
//!
//! - Declares `Arg_Array`, `Arg_Document`, `Arg_Handles`, `Arg_Items`,
//!   `Arg_Selector` and `Unwrap_Options`.
//! - `MUST NOT` define a parser in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its parser.

pub mod Arg_Array;

pub mod Arg_Document;

pub mod Arg_Handles;

pub mod Arg_Items;

pub mod Arg_Selector;

pub mod Unwrap_Options;
