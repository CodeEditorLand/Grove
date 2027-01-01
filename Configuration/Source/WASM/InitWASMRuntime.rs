//! # WASM::InitWASMRuntime: initialize a default runtime
//!
//! ## Contract
//!
//! - `Fn() -> Result<Engine::Runtime::WASMRuntime>`: async; creates a runtime
//!   with `WASMConfig::default()`.
//! - Refuses runtime creation when `WASMRuntime::new` fails (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not load or execute modules.

/// Initialize WASM runtime with default configuration.
///
/// # Examples
///
/// ```rust,no_run
/// use LibraryGrove::WASM;
///
/// # async fn example() -> anyhow::Result<()> {
/// let runtime = WASM::InitWASMRuntime::Fn().await?;
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// Returns an error when the WASM runtime cannot be created.
pub async fn Fn() -> Result<WASMRuntime> {

	WASMRuntime::new(WASMConfig::default()).await
}

use anyhow::Result;

use crate::WASM::Engine::Runtime::{
	Contract::WASMConfig::WASMConfiguration as WASMConfig,
	EngineRuntime as WASMRuntime,
};
