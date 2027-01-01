//! # Binary::Main::Entry::Methods::Transport::CreateTransport: Create transport based on arguments
//!
//! ## Contract
//!
//! - Create transport based on arguments: `grpc`, `ipc` and `wasm` select the
//!   matching channel; any other value is refused with an error naming the
//!   known transports instead of silently falling back to the default.
//!
//! ## Limits
//!
//! - The transport is built but not connected here.

impl MainEntryRow {
	/// Create transport based on arguments
	///
	/// Async because the WASM arm builds a `WASMRuntime` on the ambient
	/// reactor.
	pub(in crate::Binary::Main::Entry) async fn CreateTransport(
		args: &CLIArgs,
	) -> Result<Transport> {
		match args.transport.as_str() {
			"grpc" => {
				use crate::Transport::Channel::gRPCTransport;

				Ok(Transport::gRPC(
					gRPCTransport::ChannelgRPCTransport::New(
						&args.grpc_address,
					)
					.context("Failed to create gRPC transport")?,
				))
			},

			"ipc" => {
				use crate::Transport::Channel::IPCTransport::ChannelIPCTransport as IPCTransport;

				Ok(Transport::IPC(
					IPCTransport::New()
						.context("Failed to create IPC transport")?,
				))
			},

			"wasm" => {
				use crate::Transport::Channel::WASMTransport::ChannelWASMTransport as WASMTransportImpl;

				Ok(Transport::WASM(
					WASMTransportImpl::new(
						args.wasi,
						args.memory_limit_mb,
						args.max_execution_time_ms,
					)
					.await
					.context("Failed to create WASM transport")?,
				))
			},

			Other => {
				Err(anyhow::anyhow!(
					"Unknown transport '{}'; known transports: grpc, ipc, wasm",
					Other
				))
			},
		}
	}
}

use std::{path::PathBuf, sync::Arc};

use anyhow::{Context, Result};

use crate::{
	Binary::{
		Build::RuntimeBuild::BuildRuntimeBuild as RuntimeBuild,
		Main::{CLIArgs::CLIArgument as CLIArgs, Entry::MainEntryRow},
	},
	Transport::Strategy::Transport::StrategyTransport as Transport,
	dev_log,
};
