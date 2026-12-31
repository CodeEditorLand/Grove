//! # Binary::Build::ServiceRegister::Methods::StartHeartbeatLoop: Start heartbeat loop in a spawned background task; failures are logged
//!
//! ## Contract
//!
//! - Start heartbeat loop in a spawned background task; failures are logged.
//!   Each tick sends `grove:heartbeat` to `mountain_address` for `service_id`.
//! - Returns a `HeartbeatHandle`: `Stop().await` signals the loop, waits for
//!   the task to exit and guarantees no further heartbeat is sent; dropping the
//!   handle signals and aborts the task. A zero interval is refused with an
//!   error instead of spinning a tight heartbeat loop.
//!
//! ## Limits
//!
//! - A failed heartbeat is only logged; the loop does not retry it before the
//!   next interval and does not stop on failure.
//! - `Stop` waits for an in-flight heartbeat request to finish; it does not
//!   cancel a request already sent to Mountain.

impl BuildServiceRegister {
	/// Start heartbeat loop in a spawned background task; failures are logged.
	///
	/// # Errors
	///
	/// Returns an error when `interval_sec` is zero.
	pub async fn StartHeartbeatLoop(
		service_id:&str,

		interval_sec:u64,

		mountain_address:&str,
	) -> Result<HeartbeatHandle> {
		if interval_sec == 0 {
			anyhow::bail!(
				"Heartbeat interval for service '{}' must be at least 1 second",
				service_id
			);
		}

		dev_log!(
			"grove",
			"Starting heartbeat loop for service: {} (interval: {}s)",
			service_id,
			interval_sec
		);

		let service_id_owned = service_id.to_string();

		let mountain_address_owned = mountain_address.to_string();

		let (stop_tx, mut stop_rx) = tokio::sync::oneshot::channel::<()>();

		let task = Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			async move {
				let interval = tokio::time::Duration::from_secs(interval_sec);
	
				loop {
					tokio::select! {
						_ = &mut stop_rx => {
							dev_log!(
								"grove",
	
								"Heartbeat loop stopped for service: {}",
	
								service_id_owned
							);
	
							break;
						},
	
						_ = tokio::time::sleep(interval) => {
							match Self::SendHeartbeat(
								&service_id_owned,
	
								&mountain_address_owned,
							)
							.await
							{
								Err(e) => {
									dev_log!(
										"grove",
	
										"warn: heartbeat failed: {}",
	
										e
									);
								},
	
								Ok(_) => {},
							}
						},
					}
				}
			},
		)
		.expect("Grove task requires a Tokio runtime");

		Ok(HeartbeatHandle::new(stop_tx, task))
	}
}

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::{
	Binary::Build::ServiceRegister::{
		Contract::HeartbeatHandle::ContractHeartbeatHandle as HeartbeatHandle,
		BuildServiceRegister,
	},
	Protocol::{
		ProtocolConfig::ProtocolConfiguration as ProtocolConfig,
		SpineConnection::SpineConnectionImpl::SpineConnectionSpineConnectionImpl as SpineConnectionImpl,
	},
	dev_log,
};
