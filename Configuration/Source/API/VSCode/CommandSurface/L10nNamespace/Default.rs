//! # API::VSCode::CommandSurface::L10nNamespace::Default: default namespace
//!
//! ## Contract
//!
//! - default namespace.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Default for CommandSurfaceL10nNamespace {

	fn default() -> Self { Self::new() }
}

use std::sync::{Arc, RwLock};

use super::CommandSurfaceL10nNamespace;

use crate::Transport::Strategy::Transport::StrategyTransport as Transport;
