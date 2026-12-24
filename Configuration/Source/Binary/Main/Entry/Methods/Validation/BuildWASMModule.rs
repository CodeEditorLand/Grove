//! # Binary::Main::Entry::Methods::Validation::BuildWASMModule: Build a WASM module: read the source bytes, compile them with Wasmtime,
//!
//! ## Contract
//!
//! - Build a WASM module: read the source bytes, compile them with Wasmtime,.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Struct {
	/// Build a WASM module: read the source bytes, compile them with Wasmtime,
	/// and copy them to the output path.
	pub async fn BuildWASMModule(
		source:PathBuf,

		output:PathBuf,

		_opt_level:String,

		_target:Option<String>,
	) -> Result<BuildResult> {
		dev_log!("wasm", "Building WASM module from: {:?}", source);

		dev_log!("wasm", "Output: {:?}", output);

		let start = std::time::Instant::now();

		let bytes = std::fs::read(&source).with_context(|| {
			format!("Failed to read WASM source: {}", source.display())
		})?;

		crate::WASM::Engine::Runtime::Struct::new(
			crate::WASM::Engine::Runtime::Contract::WASMConfig::Struct::default(),
		)
		.await
		.context("Failed to create WASM runtime")?
		.CompileModule(&bytes)
		.with_context(|| {
			format!("Failed to compile WASM module: {}", source.display())
		})?;

		if let Some(parent) = output.parent() {
			if !parent.as_os_str().is_empty() {
				std::fs::create_dir_all(parent).with_context(|| {
					format!(
						"Failed to create WASM output directory: {}",
						parent.display()
					)
				})?;
			}
		}

		std::fs::write(&output, &bytes).with_context(|| {
			format!("Failed to write WASM output: {}", output.display())
		})?;

		Ok(BuildResult {
			compile_time_ms:start.elapsed().as_millis() as u64,

			output_path:output,

			success:true,
		})
	}

}

use crate::Binary::Main::Entry::Struct;

use crate::Binary::Main::Entry::Contract::BuildResult::Struct as BuildResult;

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use crate::{
	Binary::{
		Build::RuntimeBuild::Struct as RuntimeBuild,
		Main::CLIArgs::Struct as CLIArgs,
	},
	Transport::Strategy::Transport::Enum as Transport,
	dev_log,
};
