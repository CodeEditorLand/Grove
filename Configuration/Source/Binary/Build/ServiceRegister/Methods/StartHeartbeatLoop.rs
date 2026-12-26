//! # Binary::Build::ServiceRegister::Methods::StartHeartbeatLoop: Start heartbeat loop in a spawned background task; failures are logged
//!
//! ## Contract
//!
//! - Start heartbeat loop in a spawned background task; failures are logged.
//!   Each tick sends `grove:heartbeat` to `mountain_address` for `service_id`.
//!
//! ## Limits
//!
//! - The spawned task runs until the process exits; there is no stop handle.

impl Struct {
	/// Start heartbeat loop in a spawned background task; failures are logged.
	pub async fn StartHeartbeatLoop(
		service_id:&str,

		interval_sec:u64,

		mountain_address:&str,
	) -> Result<()> {
		dev_log!(
			"grove",
			"Starting heartbeat loop for service: {} (interval: {}s)",
			service_id,
			interval_sec
		);

		let service_id_owned = service_id.to_string();

		let mountain_address_owned = mountain_address.to_string();

		tokio::spawn(async move {
			loop {
				tokio::time::sleep(tokio::time::Duration::from_secs(
					interval_sec,
				))
				.await;

				match Self::SendHeartbeat(
					&service_id_owned,
					&mountain_address_owned,
				)
				.await
				{
					Err(e) => {
						dev_log!("grove", "warn: heartbeat failed: {}", e);
					},

					Ok(_) => {},
				}
			}
		});

		Ok(())
	}
}

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::{
	Binary::Build::ServiceRegister::Struct,
	Protocol::{
		ProtocolConfig::Struct as ProtocolConfig,
		SpineConnection::SpineConnectionImpl::Struct as SpineConnectionImpl,
	},
	dev_log,
};
