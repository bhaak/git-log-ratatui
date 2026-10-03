use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::main_test::test_app;
use crate::app::commands::Command;
use crate::app::input::{check_resize_start, handle_key, mouse_click};
use crate::view::Panel;

fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    KeyEvent::new(code, modifiers)
}

fn toggled_panel(commands: &[Command]) -> Option<Panel> {
    match commands {
        [Command::TogglePanel(panel)] => Some(*panel),
        _ => None,
    }
}

#[test]
fn test_uppercase_letters_toggle_panels() {
    let mut app = test_app();
    for (c, panel) in [
        ('B', Panel::Branches),
        ('C', Panel::Commits),
        ('D', Panel::Diff),
    ] {
        let cmds = handle_key(&mut app, key(KeyCode::Char(c), KeyModifiers::NONE));
        assert_eq!(toggled_panel(&cmds), Some(panel), "key {c}");
        let cmds = handle_key(&mut app, key(KeyCode::Char(c), KeyModifiers::SHIFT));
        assert_eq!(toggled_panel(&cmds), Some(panel), "key Shift+{c}");
    }
}

#[test]
fn test_lowercase_with_shift_toggles_panels() {
    let mut app = test_app();
    for (c, panel) in [
        ('b', Panel::Branches),
        ('c', Panel::Commits),
        ('d', Panel::Diff),
    ] {
        let cmds = handle_key(&mut app, key(KeyCode::Char(c), KeyModifiers::SHIFT));
        assert_eq!(toggled_panel(&cmds), Some(panel), "key shift+{c}");
    }
}

#[test]
fn test_lowercase_letters_still_set_focus() {
    let mut app = test_app();
    let cmds = handle_key(&mut app, key(KeyCode::Char('b'), KeyModifiers::NONE));
    assert!(matches!(
        cmds.as_slice(),
        [Command::SetFocus(Panel::Branches)]
    ));
}

#[test]
fn test_ctrl_b_is_not_panel_toggle() {
    let mut app = test_app();
    let cmds = handle_key(&mut app, key(KeyCode::Char('b'), KeyModifiers::CONTROL));
    assert!(matches!(cmds.as_slice(), [Command::PageUp]));
}

#[test]
fn test_panel_toggle_keys_type_text_in_search() {
    let mut app = test_app();
    app.state.ui.focus = Panel::Search;
    let cmds = handle_key(&mut app, key(KeyCode::Char('B'), KeyModifiers::SHIFT));
    assert_eq!(toggled_panel(&cmds), None);
}

#[test]
fn test_vertical_resize_disabled_when_branches_hidden() {
    let mut app = test_app();
    app.state.ui.last_size = Some((100, 40));
    app.state.ui.visibility.branches = false;
    // Column 0 would be near the zero-width branch panel's right edge.
    let cmds = check_resize_start(&app, 0, 10);
    assert!(cmds.is_empty());
}

#[test]
fn test_vertical_resize_enabled_when_all_visible() {
    let mut app = test_app();
    app.state.ui.last_size = Some((100, 40));
    let cmds = check_resize_start(&app, 20, 10);
    assert!(matches!(cmds.as_slice(), [Command::InitiateDragVertical]));
}

#[test]
fn test_horizontal_resize_disabled_when_diff_hidden() {
    let mut app = test_app();
    app.state.ui.last_size = Some((100, 40));
    app.state.ui.visibility.diff = false;
    for row in 0..40 {
        let cmds = check_resize_start(&app, 60, row);
        assert!(
            !cmds
                .iter()
                .any(|c| matches!(c, Command::InitiateDragHorizontal)),
            "row {row}"
        );
    }
}

#[test]
fn test_click_on_left_edge_with_hidden_branches_does_not_focus_branches() {
    let mut app = test_app();
    app.state.ui.last_size = Some((100, 40));
    app.state.ui.visibility.branches = false;
    let cmds = mouse_click(&app, 1, 10);
    assert!(!cmds
        .iter()
        .any(|c| matches!(c, Command::SetFocus(Panel::Branches))));
}

#[test]
fn test_esc_in_search_clears_and_leaves_search() {
    let mut app = test_app();
    app.state.ui.focus = Panel::Search;
    let cmds = handle_key(&mut app, key(KeyCode::Esc, KeyModifiers::NONE));
    assert!(matches!(
        cmds.as_slice(),
        [Command::ClearSearch, Command::LeaveSearch]
    ));
}

/// Keys that are global shortcuts elsewhere but must be typed in the search.
const TEXT_KEYS: [(char, KeyModifiers); 5] = [
    ('t', KeyModifiers::NONE),
    ('T', KeyModifiers::SHIFT),
    ('q', KeyModifiers::NONE),
    ('/', KeyModifiers::NONE),
    ('?', KeyModifiers::NONE),
];

#[test]
fn test_global_char_shortcuts_are_typed_in_search() {
    for (c, modifiers) in TEXT_KEYS {
        let mut app = test_app();
        app.state.ui.focus = Panel::Search;
        let cmds = handle_key(&mut app, key(KeyCode::Char(c), modifiers));
        let expected = c.to_string();
        assert!(
            matches!(cmds.as_slice(), [Command::SetSearch(q, _)] if *q == expected),
            "key {c} produced {cmds:?}"
        );
    }
}

#[test]
fn test_theme_key_still_global_outside_search() {
    let mut app = test_app();
    let cmds = handle_key(&mut app, key(KeyCode::Char('t'), KeyModifiers::NONE));
    assert!(matches!(cmds.as_slice(), [Command::CycleTheme]));
}

#[test]
fn test_ctrl_c_quits_from_search() {
    let mut app = test_app();
    app.state.ui.focus = Panel::Search;
    let cmds = handle_key(&mut app, key(KeyCode::Char('c'), KeyModifiers::CONTROL));
    assert!(matches!(cmds.as_slice(), [Command::Quit]));
}

#[test]
fn test_question_mark_closes_help_from_search() {
    let mut app = test_app();
    app.state.ui.focus = Panel::Search;
    app.state.ui.help_visible = true;
    let cmds = handle_key(&mut app, key(KeyCode::Char('?'), KeyModifiers::NONE));
    assert!(matches!(cmds.as_slice(), [Command::ToggleHelp]));
}
