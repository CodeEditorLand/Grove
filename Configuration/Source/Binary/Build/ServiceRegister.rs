//! # Binary::Build::ServiceRegister: register with Mountain
//!
//! ## Contract
//!
//! - `Methods::RegisterWithMountain(<Name>, <Address>, <AutoReconnect>) ->
//!   Result<ServiceRegistrationResult>`: connects to `<Address>` and sends
//!   `grove:registerService` with the registration payload; deserializes the
//!   reply, refusing an empty reply.
//! - `Methods::UnregisterFromMountain(<ID>, <Address>) -> Result<()>` and
//!   `Methods::SendHeartbeat(<ID>, <Address>) -> Result<()>`: connect to
//!   `<Address>` and send `grove:unregisterService` / `grove:heartbeat`
//!   requests. The service id is payload data, never the network endpoint.
//! - `Methods::QueryService(<ID>, <Address>) -> Result<ServiceRegistration>`:
//!   sends `grove:getServiceInfo` and deserializes the response; an empty
//!   response is refused with an error naming the service id.
//! - `Methods::ListServices(<Address>) -> Result<Vec<ServiceRegistration>>`:
//!   sends `grove:getAllServices`; an empty response yields an empty list.
//! - `Methods::UpdateRegistration(<ID>, <Address>, <Registration>) ->
//!   Result<ServiceRegistrationResult>`: sends `grove:updateService` with the
//!   service id and registration and deserializes the reply.
//! - `Methods::StartHeartbeatLoop(<ID>, <IntervalSeconds>, <Address>) ->
//!   Result<HeartbeatHandle>`: spawns a background loop that sends a heartbeat
//!   to `<Address>` every interval and logs failures; the returned handle's
//!   `Stop().await` signals the loop and waits for its task to exit, and
//!   dropping the handle signals and aborts it. A zero interval is refused.
//! - Refuses a connection, serialization, request or deserialization failure
//!   when the call returns `Err` (mechanism: `Result` with `anyhow` context).
//!
//! ## Limits
//!
//! - `AutoReconnect` is recorded in the registration metadata; each request
//!   dials a fresh transport, so a dropped connection is re-established on the
//!   next request rather than by a background reconnector.
//! - A failed heartbeat is only logged; the loop does not retry it before the
//!   next interval and does not stop on failure. `Stop` waits for an in-flight
//!   heartbeat request to finish; it does not cancel a request already sent to
//!   Mountain.
//! - The `grove:*` requests need a Mountain handler; an empty reply is refused
//!   by `RegisterWithMountain`, `UpdateRegistration` and `QueryService`.
//! - Nothing at this level: declaration file; each category owns its items'
//!   contracts.
//!
//! ## Hierarchy
//!
//! - `Contract`: `HeartbeatHandle`, `ServiceRegistration`,
//!   `ServiceRegistrationResult`, `ServiceType`.
//! - `Default`: the `Default` impl.
//! - `Methods`: `RegisterWithMountain`, `UnregisterFromMountain`,
//!   `SendHeartbeat`, `UpdateRegistration`, `QueryService`, `ListServices`,
//!   `StartHeartbeatLoop`.
//! - `Test`: the registration tests.

pub mod Contract;

pub mod Default;

pub mod Methods;

#[cfg(test)]
mod Test;

/// Service register for managing Grove's registration with Mountain
pub struct BuildServiceRegister;

use anyhow::{Context, Result};

use serde::{Deserialize, Serialize};

use crate::{
	Protocol::{
		ProtocolConfig::ProtocolConfiguration as ProtocolConfig,
		SpineConnection::SpineConnectionImpl::SpineConnectionSpineConnectionImpl as SpineConnectionImpl,
	},
	dev_log,
};
