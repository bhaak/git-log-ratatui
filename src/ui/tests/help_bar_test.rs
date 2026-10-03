use ratatui::backend::TestBackend;
use ratatui::Terminal;

use crate::theme::Theme;
use crate::ui::help_bar::render_help_modal;

/// Render the help modal into a test buffer and return its text content.
fn render_modal_text() -> String {
    let mut terminal = Terminal::new(TestBackend::new(120, 50)).unwrap();
    let theme = Theme::default();
    terminal
        .draw(|frame| render_help_modal(frame, frame.area(), "Commits", &[], &theme))
        .unwrap();
    let buffer = terminal.backend().buffer();
    buffer
        .content()
        .iter()
        .map(|cell| cell.symbol())
        .collect::<String>()
}

#[test]
fn test_help_modal_lists_panel_toggle_keys() {
    let text = render_modal_text();
    assert!(text.contains("B / C / D"));
    assert!(text.contains("Show / hide Branches / Commits / Diff"));
}

#[test]
fn test_help_modal_lists_fullscreen_key() {
    let text = render_modal_text();
    assert!(text.contains("Toggle fullscreen for focused panel"));
}
