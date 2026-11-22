//! Keyboard shortcut e2e tests.

use crate::common::{RecordingWindow, SharedTools, default_harness};
use egui_kittest::kittest::Queryable as _;
use samcad::core::model::Tool;

#[test]
fn escape_key_clears_the_selected_tool() {
    // Escape key clears active tool
    let tools = SharedTools::default();
    let mut h = default_harness(RecordingWindow::default(), tools.clone());
    h.run();

    h.get_by_label("Line").click();
    h.run();
    assert_eq!(tools.get_selected(), Some(Tool::Line));

    // Press Escape
    h.key_press(eframe::egui::Key::Escape);
    h.run();

    assert_eq!(tools.get_selected(), None);
}

#[test]
fn keyboard_shortcut_escape_clears_tool() {
    // Duplicate test for Escape shortcut (different naming convention)
    let tools = SharedTools::default();
    let mut h = default_harness(RecordingWindow::default(), tools.clone());
    h.run();

    h.get_by_label("Line").click();
    h.run();
    assert_eq!(tools.get_selected(), Some(Tool::Line));

    // Press Escape
    h.key_press(eframe::egui::Key::Escape);
    h.run();

    assert_eq!(tools.get_selected(), None);
}
