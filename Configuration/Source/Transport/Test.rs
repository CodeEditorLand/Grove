//! # Transport::Test: the transport configuration tests
//!
//! ## Contract
//!
//! - Covers `TransportConfig::TransportConfiguration::default`, the `With*`
//!   builders and `Factory::CreateDefaultTransport::Fn`.
//! - Leaves: `TestTransportConfigDefault`, `TestTransportConfigBuilder`,
//!   `TestTransportDefault`.
//! - `MUST NOT` ship: the module compiles only under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - Does not connect a transport or exercise a channel.

/// The default config carries the default connection timeout.
mod TestTransportConfigDefault;

/// The builders set the connection timeout and retry count.
mod TestTransportConfigBuilder;

/// The default transport constructs one of the non-Mist strategies.
mod TestTransportDefault;
