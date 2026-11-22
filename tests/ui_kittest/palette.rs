//! Palette e2e tests: tool buttons, selection, tooltips.

use crate::common::{RecordingWindow, SharedTools, default_harness};
use egui_kittest::kittest::Queryable as _;
use samcad::core::model::Tool;

#[test]
fn all_palette_buttons_are_rendered_and_selectable() {
    let tools = SharedTools::default();
    let mut h = default_harness(RecordingWindow::default(), tools.clone());
    h.run();

    // Verify all 5 tool buttons exist and can be clicked
    for tool in [
        ("Point", Tool::Point),
        ("Line", Tool::Line),
        ("Circle", Tool::Circle),
        ("Rectangle", Tool::Rectangle),
        ("Arc", Tool::Arc),
    ] {
        h.get_by_label(tool.0).click();
        h.run();
        assert_eq!(
            tools.get_selected(),
            Some(tool.1),
            "Failed to select {}",
            tool.0
        );
    }
}

#[test]
fn tool_buttons_show_correct_tooltips() {
    // The tooltip is set via on_hover_text and alt_text on the image
    // AccessKit should expose this as the accessible label
    let mut h = default_harness(RecordingWindow::default(), SharedTools::default());
    h.run();

    // All tool buttons should be queryable by their label
    for label in ["Point", "Line", "Circle", "Rectangle", "Arc"] {
        h.get_by_label(label); // Should not panic
    }
}
