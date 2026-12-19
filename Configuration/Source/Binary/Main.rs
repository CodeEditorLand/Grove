//! # Binary::Main: the standalone binary's entry surface
//!
//! ## Contract
//!
//! - Declares the `CLIArgs`, `Entry` and `MainResult` children and the `Test`
//!   module.
//! - Allows non-snake-case, non-camel-case, non-upper-case and unused-code
//!   lints for the binary subtree.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the children own entry, arguments
//!   and result types.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments
)]

pub mod CLIArgs;

pub mod Entry;

pub mod MainResult;

#[cfg(test)]
mod Test;
