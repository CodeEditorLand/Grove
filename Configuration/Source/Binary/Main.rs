#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments
)]

//! # Main: the standalone binary's entry surface
//!
//! ## What this is
//!
//! Schema index for the binary: the entry point, the CLI arguments and the
//! result alias each live in their own file beside this one.
//!
//! ## What it refuses
//!
//! - A definition at the index: every item has its own address, so this file
//!   cannot become a second home for any of them.
//!
//! Schema index: `Main` declares its child modules.

pub mod CLIArgs;

pub mod Entry;

pub mod MainResult;

#[cfg(test)]
mod Tests;
