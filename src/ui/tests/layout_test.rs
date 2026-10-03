use ratatui::layout::Rect;

use crate::state::PanelVisibility;
use crate::ui::layout::{compute_areas, LayoutAreas};

const FULL: Rect = Rect {
    x: 0,
    y: 0,
    width: 120,
    height: 40,
};

fn areas_with(branches: bool, commits: bool, diff: bool) -> LayoutAreas {
    let vis = PanelVisibility {
        branches,
        commits,
        diff,
    };
    compute_areas(FULL, 20, 35, &vis)
}

#[test]
fn test_all_visible_splits_columns_and_rows() {
    let areas = areas_with(true, true, true);
    assert!(areas.branch.width > 0);
    assert!(areas.table.height > 0);
    assert!(areas.diff.height > 0);
}

#[test]
fn test_hidden_branches_gives_right_column_full_width() {
    let areas = areas_with(false, true, true);
    assert_eq!(areas.branch.width, 0);
    assert_eq!(areas.right.x, 0);
    assert_eq!(areas.right.width, FULL.width);
}

#[test]
fn test_hidden_commits_gives_diff_the_table_space() {
    let all = areas_with(true, true, true);
    let areas = areas_with(true, false, true);
    assert_eq!(areas.table.height, 0);
    assert_eq!(areas.diff.height, all.table.height + all.diff.height);
}

#[test]
fn test_hidden_diff_gives_table_the_diff_space() {
    let all = areas_with(true, true, true);
    let areas = areas_with(true, true, false);
    assert_eq!(areas.diff.height, 0);
    assert_eq!(areas.table.height, all.table.height + all.diff.height);
}

#[test]
fn test_hidden_right_column_gives_branches_full_width() {
    let areas = areas_with(true, false, false);
    assert_eq!(areas.branch.width, FULL.width);
    assert_eq!(areas.right.width, 0);
    assert_eq!(areas.search.width, 0);
    assert_eq!(areas.scope.width, 0);
}
