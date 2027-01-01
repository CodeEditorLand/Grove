//! # Transport::Test::TestTransportConfigBuilder: the builders set the timeout and retry count

/// Asserts the builder methods set the connection timeout and retry count.
#[test]
fn Fn() {

	let Configuration = TransportConfig::TransportConfiguration::default()
		.WithConnectionTimeout(Duration::from_secs(10))
		.WithMaximumRetries(5);

	assert_eq!(Configuration.ConnectionTimeout.as_secs(), 10);

	assert_eq!(Configuration.MaximumRetries, 5);
}

use std::time::Duration;

use super::super::*;
