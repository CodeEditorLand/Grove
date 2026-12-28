//! # CLI::Run::Modes::RunValidation: Validate an extension manifest
//!
//! ## Contract
//!
//! - Validate an extension manifest.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Validate an extension manifest.
pub(in crate::CLI::Run) async fn Fn(
	manifest_path:PathBuf,

	detailed:bool,
) -> anyhow::Result<()> {

	crate::dev_log!(
		"extensions",

		"Validating extension manifest: {:?}",

		manifest_path
	);

	let result:ValidationResult =
		Entry::ValidateExtension(&manifest_path, detailed).await?;

	if result.is_valid {
		crate::dev_log!("extensions", "Extension manifest is valid");

		if detailed {
			Hosted::BestEffort_Stdout!("{:#?}\n", result);
		}
	} else {
		crate::dev_log!(
			"extensions",

			"error: extension manifest validation failed"
		);

		return Err(anyhow::anyhow!("Validation failed"));
	}

	Ok(())
}

use std::{path::PathBuf, sync::Arc};

use crate::{
	Binary::{
		Build::{RuntimeBuild, ServiceRegister},
		Main::Entry::{
			Contract::{
				BuildResult::Struct as BuildResult,
				ExtensionInfo::Struct as ExtensionInfo,
				ValidationResult::Struct as ValidationResult,
			},
			Struct as Entry,
		},
	},
	CLI::Verb::Enum,
	Host::Configuration::Config::Struct as HostConfig,
	Transport::{
		Channel::{
			IPCTransport::Struct as IPCTransport,
			WASMTransport::Struct as WASMTransportImpl,
			gRPCTransport,
		},
		Strategy::Transport::Enum as TransportEnum,
	},
	WASM::Engine::Runtime::{
		Contract::WASMConfig::Struct as WASMConfig,
		Struct as WASMRuntime,
	},
};
