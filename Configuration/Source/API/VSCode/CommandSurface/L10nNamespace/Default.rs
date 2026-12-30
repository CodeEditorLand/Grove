//! # API::VSCode::CommandSurface::L10nNamespace::Default: default namespace
//!
//! ## Contract
//!
//! - default namespace.
//!
//! ## Limits
//!
//! - See the item contract below for details.

impl Default for Struct {

	fn default() -> Self { Self::new() }
}

use std::sync::{Arc, RwLock};

use super::Struct;

use crate::Transport::Strategy::Transport::Enum as Transport;
