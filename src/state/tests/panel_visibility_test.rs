use crate::state::panel_visibility::PanelVisibility;
use crate::view::Panel;

#[test]
fn test_default_shows_all_panels() {
    let vis = PanelVisibility::default();
    for panel in Panel::ALL {
        assert!(vis.is_visible(panel), "{panel} should be visible");
    }
}

#[test]
fn test_set_hides_and_shows_panel() {
    let mut vis = PanelVisibility::default();
    vis.set(Panel::Branches, false);
    assert!(!vis.is_visible(Panel::Branches));
    vis.set(Panel::Branches, true);
    assert!(vis.is_visible(Panel::Branches));
}

#[test]
fn test_set_ignores_search_and_scope() {
    let mut vis = PanelVisibility::default();
    vis.set(Panel::Search, false);
    vis.set(Panel::Scope, false);
    assert_eq!(vis, PanelVisibility::default());
}

#[test]
fn test_search_and_scope_follow_right_column() {
    let mut vis = PanelVisibility::default();
    vis.set(Panel::Commits, false);
    assert!(vis.is_visible(Panel::Search));
    assert!(vis.is_visible(Panel::Scope));
    vis.set(Panel::Diff, false);
    assert!(!vis.right_column_visible());
    assert!(!vis.is_visible(Panel::Search));
    assert!(!vis.is_visible(Panel::Scope));
}

#[test]
fn test_can_hide_refuses_last_visible_panel() {
    let mut vis = PanelVisibility::default();
    assert!(vis.can_hide(Panel::Branches));
    vis.set(Panel::Branches, false);
    assert!(vis.can_hide(Panel::Commits));
    vis.set(Panel::Commits, false);
    assert!(!vis.can_hide(Panel::Diff));
}

#[test]
fn test_can_hide_false_for_hidden_panel() {
    let mut vis = PanelVisibility::default();
    vis.set(Panel::Diff, false);
    assert!(!vis.can_hide(Panel::Diff));
}

#[test]
fn test_can_hide_false_for_search_and_scope() {
    let vis = PanelVisibility::default();
    assert!(!vis.can_hide(Panel::Search));
    assert!(!vis.can_hide(Panel::Scope));
}
