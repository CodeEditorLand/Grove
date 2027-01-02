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

impl HostServer {
	/// Create the gRPC adapter state over a live extension host.
	pub fn new(host: Arc<ExtensionHostImpl>) -> Self {
		let (events, _) = tokio::sync::broadcast::channel(256);

		Self {
			configuration: Arc::new(RwLock::new(BBTreeMap::new())),

			events,

			host,

			modules: Arc::new(Mutex::new(BBTreeMap::new())),

			started_at: Hosted::Time::System_Clock::System_Clock::New(),
		}
	}
}

impl HostService {
	/// Wrap adapter state in the tonic service value.
	pub fn new(server: Arc<HostServer>) -> Self { Self { server } }
}

use std::sync::Arc;

use tokio::sync::{Mutex, RwLock};
use bbtree::unsync::BBTreeMap;

use crate::Host::{
	Extension::ExtensionHost::ExtensionExtensionHost as ExtensionHostImpl,
	Server::{HostServer, HostService},
};
