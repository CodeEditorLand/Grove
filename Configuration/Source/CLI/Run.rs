//! # CLI::Run: the one dispatcher
//!
//! ## Contract
//!
//! - `Fn::Fn(Verb: Option<Enum>) -> anyhow::Result<()>`: dispatch each parsed
//!   verb to the mode it names; `None` is refused because every mode needs a
//!   verb.
//! - `MUST` cover every `CLI::Verb::CLIVerbEnum` variant with a named arm (mechanism:
//!   exhaustive `match`).
//! - `MUST` refuse an unrecognised `--Transport` value naming the known
//!   transports (`grpc`, `ipc`, `wasm`) instead of falling back to the default.
//! - Refuses a validation or build result that reports failure (mechanism:
//!   `anyhow::Result`).
//! - `MUST` apply `--Verbose` and `--LogFormat`: `Setup::InitLogging::Fn`
//!   installs a tracing subscriber with max level `WARN`/`INFO`/`DEBUG`/`TRACE`
//!   for verbose 0/1/2/3+ and JSON output when the format is `json`.
//! - `Standalone` applies the WASI capability flags (`--PreopenedDir`,
//!   `--PreopenedDirRw`, `--WasiEnv`, `--AllowNetwork`) and the engine cache
//!   flags (`--CacheDir`, `--EnableCache`) to the host's `WASMConfig`; a
//!   malformed directory or environment grant is refused before the host is
//!   built.
//!
//! ## Limits
//!
//! - Dispatches only; each mode's build, service and validation work lives in
//!   `Binary::Main::Entry` and the transport modules.
//! - Installs the global tracing subscriber once; a second call replaces
//!   nothing.
//!
//! Because: an exhaustive `match` over `CLI::Verb::CLIVerbEnum` means a new verb
//! cannot be parsed and then silently ignored.
//!
//! Implementation detail: `Setup::{InitLogging, Parse_PreopenedDir}` and
//! `Modes::{RunStandalone, RunService, RunValidation, RunBuild, RunList,
//! KeepRunning}` are private helpers used by `Fn::Fn` alone.
//!
//! ## Hierarchy
//!
//! - `Fn`: the dispatcher.
//! - `Modes`: the verb modes.
//! - `Setup`: logging and argument parsing helpers.

pub mod Fn;

pub mod Modes;

pub mod Setup;
