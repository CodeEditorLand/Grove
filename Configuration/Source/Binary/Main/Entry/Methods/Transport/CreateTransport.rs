//! # Binary::Main::Entry::Methods::Transport::CreateTransport: Create transport based on arguments
//!
//! ## Contract
//!
//! - Create transport based on arguments.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::Binary::Main::Entry::Struct;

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

impl Struct {
	/// Create transport based on arguments
	///
	/// Async because the WASM arm builds a `WASMRuntime` on the ambient
	/// reactor.
	pub(in crate::Binary::Main::Entry) async fn CreateTransport(args:&CLIArgs) -> Result<Transport> {
		match args.transport.as_str() {
			"grpc" => {
				use crate::Transport::Channel::GRPCTransport;

				Ok(Transport::gRPC(
					GRPCTransport::Struct::New(&args.grpc_address)
						.context("Failed to create gRPC transport")?,
				))
			},

			"ipc" => {
				use crate::Transport::Channel::IPCTransport::Struct as IPCTransport;

				Ok(Transport::IPC(
					IPCTransport::New()
						.context("Failed to create IPC transport")?,
				))
			},

			"wasm" => {
				use crate::Transport::Channel::WASMTransport::Struct as WASMTransportImpl;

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

			_ => Ok(Transport::default()),
		}
	}

}
