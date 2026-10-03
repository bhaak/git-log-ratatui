pub mod branch;
pub mod commit;
pub mod diff;
pub mod panel_visibility;
pub mod search;
pub mod ui;

pub use branch::BranchState;
pub use commit::CommitTableState;
pub use diff::DiffState;
pub use panel_visibility::PanelVisibility;
pub use search::SearchState;
pub use ui::UiState;

#[cfg(test)]
#[path = "tests/mod.rs"]
mod tests;
