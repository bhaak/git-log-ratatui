use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use super::main_test::test_app;
use crate::app::commands::Command;
use crate::app::input::handle_key;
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
