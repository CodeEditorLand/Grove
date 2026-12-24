//! # VSCode::WorkspaceSurface::WorkspaceFs::Methods::Construction::New: Create a new filesystem namespace with no transport
//!
//! ## Contract
//!
//! - Create a new filesystem namespace with no transport.
//!
//! ## Limits
//!
//! - See the item contract below for details.

use crate::API::VSCode::WorkspaceSurface::WorkspaceFs::Struct;

use std::sync::Arc;

use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json;

use crate::{Transport::Strategy::Transport::Enum as Transport, dev_log};

impl Struct {
	/// Create a new filesystem namespace with no transport.
	pub fn new() -> Self { Self { transport:None } }
}
