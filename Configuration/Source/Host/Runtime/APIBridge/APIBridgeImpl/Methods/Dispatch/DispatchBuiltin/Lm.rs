//! # Host::Runtime::APIBridge::APIBridgeImpl::Methods::Dispatch::DispatchBuiltin::Lm: Lm built-in dispatch arm leaves
//!
//! ## Contract
//!
//! - Declares the one-arm dispatch leaves in the `Lm` family; each child owns one
//!   original `DispatchBuiltin` method arm through its nameless `Fn`.
//! - `MUST NOT` define dispatch here; each leaf owns one arm.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod SelectChatModels;
pub mod Tools;
pub mod InvokeTool;
pub mod OnDidChangeChatModels;
pub mod RegisterTool;
pub mod RegisterMcpServerDefinitionProvider;
pub mod RegisterLanguageModelChatProvider;
pub mod ComputeEmbeddings;
pub mod EmbeddingModels;
pub mod RegisterEmbeddingsProvider;
pub mod RegisterToolDefinition;
pub mod FileIsIgnored;
pub mod RegisterIgnoredFileProvider;
pub mod McpServerDefinitions;
pub mod OnDidChangeMcpServerDefinitions;
pub mod OnDidChangeEmbeddingModels;
pub mod OnDidChangeChatRequestTools;
