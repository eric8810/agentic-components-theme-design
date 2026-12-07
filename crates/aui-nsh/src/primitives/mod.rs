//! All Agentic UI Standard (AUI) Primitives implemented on NSH:
//! - Original 15 Beautiful UI primitives + controlled v1.0 Fluent Builders (`builders`)
//! - 10 Track B next-generation Agent primitives (`AuiMarkdown`, `AuiTerminalStream`,
//!   `AuiFileTree`, `AuiCodeDiffEditor`, `AuiPermissionCard`, `AuiTokenBudgetMeter`,
//!   `AuiSubagentTree`, `AuiArtifactViewer`, `AuiCitationInspector`, `AuiMultimodalVoiceBar`)

pub mod agent_screen;
pub mod approval_card;
#[cfg(feature = "workspace")]
pub mod artifact_viewer;
pub mod builders;
pub mod citation_inspector;
pub mod code_diff_editor;
pub mod context_cards;
pub mod diff_table;
#[cfg(feature = "workspace")]
pub mod file_tree;
pub mod insight_cards;
pub mod loading_state;
pub mod permission_card;
pub mod prompt_bar;
pub mod recommendation_card;
pub mod records_table;
pub mod rich_markdown;
pub mod selection_actions;
pub mod sidebar_nav;
pub mod streaming_text;
pub mod subagent_tree;
pub mod task_rows;
pub mod terminal_stream;
pub mod thinking_state;
pub mod token_budget;
pub mod tool_chips;
pub mod voice_bar;

pub use agent_screen::*;
pub use approval_card::*;
#[cfg(feature = "workspace")]
pub use artifact_viewer::*;
pub use builders::*;
pub use citation_inspector::*;
pub use code_diff_editor::*;
pub use context_cards::*;
pub use diff_table::*;
#[cfg(feature = "workspace")]
pub use file_tree::*;
pub use insight_cards::*;
pub use loading_state::*;
pub use permission_card::*;
pub use prompt_bar::*;
pub use recommendation_card::*;
pub use records_table::*;
pub use rich_markdown::*;
pub use selection_actions::*;
pub use sidebar_nav::*;
pub use streaming_text::*;
pub use subagent_tree::*;
pub use task_rows::*;
pub use terminal_stream::*;
pub use thinking_state::*;
pub use token_budget::*;
pub use tool_chips::*;
pub use voice_bar::*;
