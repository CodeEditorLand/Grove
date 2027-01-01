//! # Host::Server::Methods::Serve: bind and serve the Grove gRPC host adapter
//!
//! ## Contract
//!
//! - `Fn(<Arc<Struct>>, <ListenAddress>) -> Result<()>`: parses the listen
//!   address as a `SocketAddr`, serves `GroveServiceServer` and
//!   `GroveEventStreamServer` over tonic on it, waits for Ctrl+C, then shuts
//!   the extension host down.
//! - Returns an error when the address is invalid or the server fails.
//!
//! ## Limits
//!
//! - Binds the address directly (no TLS, no authentication interceptor).
//! - A shutdown error is logged, not returned: the server has already stopped.

/// Serve the Grove host adapter until Ctrl+C, then shut the host down.
pub async fn Fn(
	server: Arc<HostServer>,

	address: String,
) -> anyhow::Result<()> {
	let bind: std::net::SocketAddr = address.parse().with_context(|| {
		format!("invalid Grove host listen address '{}'", address)
	})?;

	dev_log!("grpc", "Grove host gRPC server listening on {}", bind);

	tonic::transport::Server::builder()
		.add_service(GroveServiceServer::new(HostService::new(Arc::clone(
			&server,
		))))
		.add_service(GroveEventStreamServer::new(HostService::new(Arc::clone(
			&server,
		))))
		.serve_with_shutdown(bind, async {
			let _ = tokio::signal::ctrl_c().await;

			dev_log!("grpc", "Grove host gRPC server received Ctrl+C");
		})
		.await
		.context("Grove host gRPC server failed")?;

	if let Err(error) = server.host.shutdown().await {
		dev_log!("lifecycle", "warn: Grove host shutdown reported: {}", error);
	}

	Ok(())
}

use std::sync::Arc;

use anyhow::Context;

use crate::{
	Host::Server::{HostServer, HostService},
	Transport::Channel::gRPCTransport::Generated::{
		grove_event_stream_server::GroveEventStreamServer,
		grove_service_server::GroveServiceServer,
	},
	dev_log,
};
