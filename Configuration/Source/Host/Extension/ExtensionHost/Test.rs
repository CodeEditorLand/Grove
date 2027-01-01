//! # Host::Extension::ExtensionHost::Test: host tests
//!
//! ## Contract
//!
//! - Covers host state equality, default stats and default host config.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - No test here starts a host or transport.

#[cfg(test)]
mod Test {
	#[tokio::test]
	async fn test_host_state() {
		assert_eq!(HostState::Created, HostState::Created);

		assert_eq!(HostState::Ready, HostState::Ready);

		assert_eq!(HostState::Running, HostState::Running);
	}

	#[test]
	fn test_host_stats_default() {
		let stats = HostStatsRow::From_Body(
			String::from("Grove.HostStats"),

			HostStats::default(),
		);

		assert_eq!(stats.Body.loaded_extensions, 0);

		assert_eq!(stats.Body.active_extensions, 0);
	}

	#[test]
	fn test_host_config_default() {
		let config = HostConfig::default();

		assert_eq!(config.max_extensions, 100);

		assert_eq!(config.lazy_activation, true);
	}

	use crate::Host::{
		Configuration::Config::ConfigurationConfiguration as HostConfig,
		Extension::ExtensionHost::Contract::{
			HostState::ContractHostState as HostState,
			HostStats::{ContractHostStats as HostStats, HostStatsRow},
		},
	};
}
