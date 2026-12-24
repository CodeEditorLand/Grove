//! # VSCode::WindowSurface::Window::Methods::Surfaces: Surfaces methods
//!
//! ## Contract
//!
//! - Declares the children `CreateInputBox`, `CreateOutputChannel`,
//!   `CreateQuickPick`, `CreateTerminal`, `CreateTextEditorDecorationType`,
//!   `CreateTreeView`, `CreateTreeViewWithOptions`, `CreateWebviewPanel`;
//!   each leaf holds one single-method `impl Struct`.
//! - `MUST NOT` define a method in this file; each child owns one.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each category owns its methods.

pub mod CreateInputBox;

pub mod CreateOutputChannel;

pub mod CreateQuickPick;

pub mod CreateTerminal;

pub mod CreateTextEditorDecorationType;

pub mod CreateTreeView;

pub mod CreateTreeViewWithOptions;

pub mod CreateWebviewPanel;
