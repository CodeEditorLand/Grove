//! # Transport::Test::TestTransportConfigDefault: the default config carries the default connection timeout

/// Asserts the default config carries the default connection timeout.
#[test]
fn Fn() {
	assert_eq!(
		TransportConfig::TransportConfiguration::default()
			.ConnectionTimeout
			.as_millis(),
		Limit::DefaultConnectionTimeoutMilliseconds::Const as u128
	);
}

use super::super::*;
