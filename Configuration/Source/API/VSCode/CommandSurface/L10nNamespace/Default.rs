//! # API::VSCode::CommandSurface::L10nNamespace::Default: default namespace
//!
//! ## Contract
//!
//! - default namespace.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use super::Struct;

use std::sync::{Arc, RwLock};

use crate::Transport::Strategy::Transport::Enum as Transport;

impl Default for Struct {
	fn default() -> Self { Self::new() }
}
