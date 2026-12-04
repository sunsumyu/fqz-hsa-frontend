//! Deep Module: PromptsManager
//!
//! Internal components:
//! - `version`: Value Object for safe semantic version parsing and bumping.
//! - `sidebar`: Left navigation panel listing CoT prompt templates.
//! - `editor`: Main editor pane for system prompt markdown and version bump form.
//! - `timeline`: Version evolution timeline with rollback triggers.
//! - `diff_modal`: Side-by-side version comparison dialog.
//! - `styles`: Isolated CSS stylesheets.
//! - `page`: Top-level orchestrator.
//!
//! Public Interface:
//! - `PromptsManagerPage`: The route view component.
//! - `PromptVersion`: The semantic version Value Object.

pub mod version;
pub mod styles;
pub mod sidebar;
pub mod timeline;
pub mod diff_modal;
pub mod editor;
pub mod page;

pub use page::PromptsManagerPage;
pub use version::PromptVersion;
