//! # CLI::Run::Fn::Fn: Dispatch one parsed verb to the mode it names
//!
//! ## Contract
//!
//! - Dispatch one parsed verb to the mode it names.
//!
//! ## Limits
//!
//! - See the item contract below for details.

/// Dispatch one parsed verb to the mode it names.
///
/// # Errors
///
/// Returns the mode's error, or a refusal when no verb was given.
pub async fn Fn(Verb:Option<Enum>) -> anyhow::Result<()> {
	match Verb {
		Some(Enum::Standalone {
			Common,
			Extension,
			Transport,
			gRPCAddress,
			Wasi,
			MemoryLimitMb,
			MaxExecutionTimeMs,
			PreopenedDir,
			PreopenedDirRw,
			WasiEnv,
			AllowNetwork,
			CacheDir,
			EnableCache,
		}) => {
			InitLogging(Common.Verbose, &Common.LogFormat)?;

			RunStandalone(
				Extension,
				Transport,
				gRPCAddress,
				Wasi,
				MemoryLimitMb,
				MaxExecutionTimeMs,
				PreopenedDir,
				PreopenedDirRw,
				WasiEnv,
				AllowNetwork,
				CacheDir,
				EnableCache,
			)
			.await
		},

		Some(Enum::Service {
			Common,
			MountainAddress,
			ServiceName,
			AutoReconnect,
		}) => {
			InitLogging(Common.Verbose, &Common.LogFormat)?;

			RunService(MountainAddress, ServiceName, AutoReconnect).await
		},

		Some(Enum::Validate { Common, ManifestPath, Detailed }) => {
			InitLogging(Common.Verbose, &Common.LogFormat)?;

			RunValidation(ManifestPath, Detailed).await
		},

		Some(Enum::Build { Common, Source, Output, OptLevel, Target }) => {
			InitLogging(Common.Verbose, &Common.LogFormat)?;

			RunBuild(Source, Output, OptLevel, Target).await
		},

		Some(Enum::List { Common, Detailed }) => {
			InitLogging(Common.Verbose, &Common.LogFormat)?;

			RunList(Detailed).await
		},

		None => {
			Err(anyhow::anyhow!(
				"Grove needs a verb: Standalone, Service, Validate, Build or \
				 List"
			))
		},
	}
}

use crate::CLI::Run::Setup::InitLogging::Fn as InitLogging;
use crate::CLI::Run::Modes::RunStandalone::Fn as RunStandalone;
use crate::CLI::Run::Modes::RunService::Fn as RunService;
use crate::CLI::Run::Modes::RunValidation::Fn as RunValidation;
use crate::CLI::Run::Modes::RunBuild::Fn as RunBuild;
use crate::CLI::Run::Modes::RunList::Fn as RunList;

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
			GRPCTransport,
			IPCTransport::Struct as IPCTransport,
			WASMTransport::Struct as WASMTransportImpl,
		},
		Strategy::Transport::Enum as TransportEnum,
	},
	WASM::Engine::Runtime::{
		Contract::WASMConfig::Struct as WASMConfig,
		Struct as WASMRuntime,
	},
};
