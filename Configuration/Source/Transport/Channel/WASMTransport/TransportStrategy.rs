//! # Transport::Channel::WASMTransport::TransportStrategy: strategy implementation
//!
//! ## Contract
//!
//! - Implements `TransportStrategy::Trait` for `Struct`: `connect` sets the
//!   connected flag, `close` clears it, `send` parses
//!   `module_id:function_name:base64_args` and calls `CallWASMFunction`,
//!   `SendNoResponse` delegates to `send`, `IsConnected` reads the relaxed
//!   atomic and `TransportType` returns `WASM`.
//!
//! ## Limits
//!
//! - `send` refuses a disconnected transport (`NotConnected`), invalid UTF-8,
//!   fewer than three fields or invalid base64 (`InvalidRequest`), and a call
//!   failure (`FunctionCallFailed`).

use async_trait::async_trait;

use super::Struct;

use crate::Transport::{
	Channel::WASMTransport::Contract::WASMTransportError::Enum as WASMTransportError,
	Strategy::{
		TransportStrategy::Trait as TransportStrategy,
		TransportType::Enum as TransportType,
	},
};' $implRaw

# Test
$test = (Slice $L 612 720)
$testImports = @'
use std::sync::Arc;

	use crate::{
		Transport::{
			Channel::WASMTransport::{
				Contract::WASMModuleInfo::Struct as WASMModuleInfo,
				Struct as WASMTransportImpl,
			},
			Strategy::TransportStrategy::Trait as TransportStrategy,
		},
		WASM::Engine::{
			MemoryManager::Struct as MemoryManagerImpl,
			Runtime::{
				Contract::WASMConfig::Struct as WASMConfig,
				Struct as WASMRuntime,
			},
		},
	};

