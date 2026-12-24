//! # Transport::Test::TestTransportConfigDefault: the default config carries the default connection timeout

use super::super::*;

/// Asserts the default config carries the default connection timeout.
#[test]
fn Fn() {
	assert_eq!(
		TransportConfig::Struct::default().ConnectionTimeout.as_millis(),
		Limit::DefaultConnectionTimeoutMilliseconds::Const as u128
	);
}
