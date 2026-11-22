//! Main bar e2e tests: app title, file menu, window controls.

use crate::common::{RecordingWindow, SharedTools, default_harness};
use egui_kittest::kittest::Queryable as _;

#[test]
fn main_bar_renders_app_title_and_file_menu() {
    let mut h = default_harness(RecordingWindow::default(), SharedTools::default());
    h.run();

    let expected_title = format!("SamCad v{}", env!("CARGO_PKG_VERSION"));
    h.get_by_label(&expected_title);
    h.get_by_label("File");
}

#[test]
fn file_menu_opens_and_shows_all_items() {
    let mut h = default_harness(RecordingWindow::default(), SharedTools::default());
    h.run();

    // Open File menu
    h.get_by_label("File").click();
    h.run();

    // Verify all menu items are present
    h.get_by_label("New Project");
    h.get_by_label("Open Project");
    h.get_by_label("Save");
    h.get_by_label("Save As...");
    h.get_by_label("Export");
}

#[test]
fn window_close_button_sends_the_close_action() {
    let window = RecordingWindow::default();
    let mut h = default_harness(window.clone(), SharedTools::default());
    h.run();

    // The window buttons render glyphs; their accessible label is the glyph,
    // not the hover tooltip.
    h.get_by_label("×").click();
    h.run();

    assert_eq!(window.calls(), ["close"]);
}

#[test]
fn window_minimize_button_sends_the_minimize_action() {
    let window = RecordingWindow::default();
    let mut h = default_harness(window.clone(), SharedTools::default());
    h.run();

    h.get_by_label("−").click();
    h.run();

    assert_eq!(window.calls(), ["minimize"]);
}

#[test]
fn menu_items_have_correct_labels() {
    let mut h = default_harness(RecordingWindow::default(), SharedTools::default());
    h.run();

    h.get_by_label("File").click();
    h.run();

    // Verify all menu items from the view_model
    let items = [
        "New Project",
        "Open Project",
        "Save",
        "Save As...",
        "Export",
    ];
    for item in items {
        h.get_by_label(item);
    }
}
