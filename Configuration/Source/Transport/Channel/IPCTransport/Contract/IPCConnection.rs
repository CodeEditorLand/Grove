//! # Transport::Channel::IPCTransport::Contract::IPCConnection: platform stream type
//!
//! ## Contract
//!
//! - `ContractIPCConnectionTypeType`: a Unix domain socket on Unix, a
//!   named-pipe client on Windows and `()` on other platforms.
//!
//! ## Limits
//!
//! - `cfg`-exclusive aliases of one semantic type.

/// Platform connection type: a Unix domain socket or a Windows named pipe.
#[cfg(unix)]
pub(in crate::Transport::Channel::IPCTransport) type ContractIPCConnectionTypeType =
	tokio::net::UnixStream;

/// Platform connection type: a Unix domain socket or a Windows named pipe.
#[cfg(windows)]
pub(in crate::Transport::Channel::IPCTransport) type ContractIPCConnectionTypeType =
	tokio::net::windows::named_pipe::NamedPipeClient;

/// Placeholder connection type for unsupported platforms.
#[cfg(not(any(unix, windows)))]
pub(in crate::Transport::Channel::IPCTransport) type ContractIPCConnectionTypeType =
	();
