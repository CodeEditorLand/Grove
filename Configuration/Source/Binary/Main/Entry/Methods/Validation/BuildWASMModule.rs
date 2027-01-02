//! # Binary::Main::Entry::Methods::Validation::BuildWASMModule: build a WASM module: read the source bytes, compile them with Wasmtime, and copy them to the output path
//!
//! ## Contract
//!
//! - build a WASM module: read the source bytes, compile them with Wasmtime,
//!   and copy them to the output path.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl MainEntryRow {
	/// Build a WASM module: read the source bytes, compile them with Wasmtime,
	/// and copy them to the output path.
	pub async fn BuildWASMModule(
		source: PathBuf,

		output: PathBuf,

		_opt_level: String,

		_target: Option<String>,
	) -> Result<BuildResultRow> {
		dev_log!("wasm", "Building WASM module from: {:?}", source);

		dev_log!("wasm", "Output: {:?}", output);

		let Clock = Hosted::Time::System_Clock::System_Clock::New();

		let bytes = Hosted::File::Reads::Bytes::Fn(&source)
			.map_err(anyhow::Error::msg)
			.with_context(|| {
				format!("Failed to read WASM source: {}", source.display())
			})?;

		crate::WASM::Engine::Runtime::EngineRuntime::new(
			crate::WASM::Engine::Runtime::Contract::WASMConfig::WASMConfiguration::default(
			),
		)
		.await
		.context("Failed to create WASM runtime")?
		.CompileModule(&bytes)
		.with_context(|| {
			format!("Failed to compile WASM module: {}", source.display())
		})?;

		if let Some(parent) = output.parent() {
			if !parent.as_os_str().is_empty() {
				Hosted::File::Writes::Ensure::Fn(parent)
					.map_err(anyhow::Error::msg)
					.with_context(|| {
						format!(
							"Failed to create WASM output directory: {}",
							parent.display()
						)
					})?;
			}
		}

		Hosted::File::Writes::WriteAtomicBytes::Fn(&output, &bytes)
			.map_err(anyhow::Error::msg)
			.with_context(|| {
				format!("Failed to write WASM output: {}", output.display())
			})?;

		let ID = output.display().to_string();

		Ok(BuildResultRow::From_Body(
			ID,
			BuildResult {
				compile_time_ms: Clock.Uptime().as_millis() as u64,

				output_path: output,

				success: true,
			},
		))
	}
}

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use crate::{
	Binary::{
		Build::RuntimeBuild::BuildRuntimeBuild as RuntimeBuild,
		Main::{
			CLIArgs::CLIArgument as CLIArgs,
			Entry::{
				Contract::BuildResult::{
					BuildResultRow,
					ContractBuildResult as BuildResult,
				},
				MainEntryRow,
			},
		},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
