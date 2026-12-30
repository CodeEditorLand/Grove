//! # Host::Server::Methods::Construction: construct the adapter state and service
//!
//! ## Contract
//!
//! - `Struct::new(<Arc<ExtensionHost>>) -> Self`: seeds an empty event
//!   broadcast channel (capacity 256), empty configuration and module maps, and
//!   records the start instant.
//! - `HostService::new(<Arc<Struct>>) -> Self`: wraps adapter state for tonic.
//!
//! ## Limits
//!
//! - Constructs the adapter only; serving is `Methods::Serve::Fn`.

impl Struct {

	/// Create the gRPC adapter state over a live extension host.
	pub fn new(host:Arc<ExtensionHostImpl>) -> Self {
		let (events, _) = tokio::sync::broadcast::channel(256);

		Self {
			configuration:Arc::new(RwLock::new(HashMap::new())),

			events,

			host,

			modules:Arc::new(Mutex::new(HashMap::new())),

			started_at:Hosted::Time::System_Clock::New(),
		}
	}
}

impl HostService {

	/// Wrap adapter state in the tonic service value.
	pub fn new(server:Arc<Struct>) -> Self { Self { server } }
}

use std::{collections::HashMap, sync::Arc};

use tokio::sync::{Mutex, RwLock};

use crate::Host::{
	Extension::ExtensionHost::Struct as ExtensionHostImpl,
	Server::{HostService, Struct},
};
