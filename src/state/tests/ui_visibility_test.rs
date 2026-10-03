use crate::app::commands::{Command, Effect};
use crate::state::UiState;
use crate::view::Panel;

fn new_state() -> UiState {
    UiState::new(20, 35, 10)
}

#[test]
fn test_toggle_panel_hides_and_shows() {
    let mut state = new_state();
    let effects = state.handle_command(&Command::TogglePanel(Panel::Branches));
    assert!(!state.visibility.branches);
    assert!(effects.iter().any(|e| matches!(e, Effect::SetDirty)));
    state.handle_command(&Command::TogglePanel(Panel::Branches));
    assert!(state.visibility.branches);
}

#[test]
fn test_toggle_focused_panel_moves_focus_to_next_visible() {
    let mut state = new_state();
    state.focus = Panel::Branches;
    state.handle_command(&Command::TogglePanel(Panel::Branches));
    assert_eq!(state.focus, Panel::Commits);
}

#[test]
fn test_toggle_diff_while_focused_wraps_to_search() {
    let mut state = new_state();
    state.focus = Panel::Diff;
    state.handle_command(&Command::TogglePanel(Panel::Diff));
    assert_eq!(state.focus, Panel::Search);
}

#[test]
fn test_hiding_commits_and_diff_moves_focus_to_branches() {
    let mut state = new_state();
    state.handle_command(&Command::TogglePanel(Panel::Commits));
    state.focus = Panel::Search;
    state.handle_command(&Command::TogglePanel(Panel::Diff));
    assert_eq!(state.focus, Panel::Branches);
}

#[test]
fn test_toggle_refuses_last_visible_panel() {
    let mut state = new_state();
    state.handle_command(&Command::TogglePanel(Panel::Branches));
    state.handle_command(&Command::TogglePanel(Panel::Commits));
    state.handle_command(&Command::TogglePanel(Panel::Diff));
    assert!(state.visibility.diff);
    assert!(state.status_message.is_some());
    assert!(state.status_expiry.is_some());
}

#[test]
fn test_toggle_panel_exits_fullscreen() {
    let mut state = new_state();
    state.fullscreen = Some(Panel::Commits);
    state.handle_command(&Command::TogglePanel(Panel::Branches));
    assert!(state.fullscreen.is_none());
}

#[test]
fn test_focus_next_skips_hidden_panel() {
    let mut state = new_state();
    state.handle_command(&Command::TogglePanel(Panel::Branches));
    state.focus = Panel::Scope;
    state.handle_command(&Command::FocusNext);
    assert_eq!(state.focus, Panel::Commits);
}

#[test]
fn test_focus_prev_skips_hidden_panel() {
    let mut state = new_state();
    state.handle_command(&Command::TogglePanel(Panel::Branches));
    state.focus = Panel::Commits;
    state.handle_command(&Command::FocusPrev);
    assert_eq!(state.focus, Panel::Scope);
}

#[test]
fn test_focus_next_skips_hidden_right_column() {
    let mut state = new_state();
    state.handle_command(&Command::TogglePanel(Panel::Commits));
    state.handle_command(&Command::TogglePanel(Panel::Diff));
    state.handle_command(&Command::FocusNext);
    assert_eq!(state.focus, Panel::Branches);
}

#[test]
fn test_set_focus_shows_hidden_panel() {
    let mut state = new_state();
    state.handle_command(&Command::TogglePanel(Panel::Diff));
    state.handle_command(&Command::SetFocus(Panel::Diff));
    assert!(state.visibility.diff);
    assert_eq!(state.focus, Panel::Diff);
}

#[test]
fn test_leave_search_focuses_commits() {
    let mut state = new_state();
    state.focus = Panel::Search;
    let effects = state.handle_command(&Command::LeaveSearch);
    assert_eq!(state.focus, Panel::Commits);
    assert!(effects.iter().any(|e| matches!(e, Effect::SetDirty)));
}

#[test]
fn test_leave_search_falls_back_to_diff_when_commits_hidden() {
    let mut state = new_state();
    state.handle_command(&Command::TogglePanel(Panel::Commits));
    state.focus = Panel::Search;
    state.handle_command(&Command::LeaveSearch);
    assert_eq!(state.focus, Panel::Diff);
}

#[test]
fn test_focus_search_shows_commits_when_right_column_hidden() {
    let mut state = new_state();
    state.handle_command(&Command::TogglePanel(Panel::Commits));
    state.handle_command(&Command::TogglePanel(Panel::Diff));
    state.handle_command(&Command::FocusSearchClear);
    assert_eq!(state.focus, Panel::Search);
    assert!(state.visibility.commits);
    assert!(state.visibility.is_visible(Panel::Search));
}
