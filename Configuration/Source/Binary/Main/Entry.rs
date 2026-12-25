//! # Binary::Main::Entry: the Grove binary entry point
//!
//! ## Contract
//!
//! - `Methods::Dispatch::Run::run(<Args>) -> Result<()>`: dispatches on `mode`
//!   (`standalone`, `service`, `validate`) and returns an error for any other
//!   value.
//! - `Methods::Modes::RunStandalone`: creates the transport, builds the host
//!   with the CLI limits, optionally loads and activates an extension, waits
//!   for Ctrl+C and shuts the host down.
//! - `Methods::Modes::RunService`: logs registration with Mountain only when
//!   the `gRPC` feature is enabled, then waits for Ctrl+C.
//! - `Methods::Modes::RunValidation`: validates the extension path required by
//!   `--extension`, failing when the manifest is missing or invalid.
//! - `Methods::Validation::ValidateExtension(<Path>, <Detailed>) ->
//!   Result<ValidationResult>`: checks path existence and parses
//!   `package.json`; reports errors in the result.
//! - `Methods::Validation::BuildWASMModule(<Source>, <Output>, <OptLevel>,
//!   <Target>) -> Result<BuildResult>`: reads the `.wasm` source, compiles it
//!   with `WASMRuntime::CompileModule`, copies the bytes to `<Output>`
//!   (creating its parent directory) and returns the measured compile time;
//!   refuses an unreadable source, a module Wasmtime rejects, or an unwritable
//!   output.
//! - `Methods::Validation::ListExtensions(<Detailed>) ->
//!   Result<Vec<ExtensionInfo>>`: discovers extensions from the host's
//!   configured discovery paths, reads each `package.json` for `name` and
//!   `version`, and reports `is_active: false`; a directory without a readable
//!   manifest is skipped.
//! - Refuses an unknown mode or a failed extension activation when the call
//!   returns `Err` (mechanism: `anyhow::Result`).
//!
//! ## Limits
//!
//! - `BuildWASMModule` validates and copies a pre-built `.wasm` file; it does
//!   not invoke rustc/cargo for a `wasm32-wasi` source tree, and `<OptLevel>`
//!   and `<Target>` are accepted but unused.
//! - `ListExtensions` reports discovery state only: it creates a fresh manager
//!   (default discovery paths) and marks every entry inactive rather than
//!   querying a running host's activation state.
//! - `RunService` does not honour `auto_reconnect` and skips registration
//!   without the `gRPC` feature.
//! - `WaitForShutdown` panics if the Ctrl+C listener cannot be installed.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `BuildResult`, `ExtensionInfo`, `ValidationResult`.
//! - `Default`: the `Default` impl.
//! - `Methods`: `Dispatch`, `Modes`, `Transport`, `Validation`.
//! - `Test`: the entry tests.

pub mod Contract;

pub mod Default;

pub mod Methods;

#[cfg(test)]
mod Test;

/// Grove entry point manager
pub struct Struct;

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use crate::{
	Binary::{
		Build::RuntimeBuild::Struct as RuntimeBuild,
		Main::{
			CLIArgs::Struct as CLIArgs,
			Entry::Contract::{
				BuildResult::Struct as BuildResult,
				ExtensionInfo::Struct as ExtensionInfo,
				ValidationResult::Struct as ValidationResult,
			},
		},
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
