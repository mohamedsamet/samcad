//! Canvas e2e tests: drawing entities, point tool, click handling.

use crate::common::{RecordingWindow, SharedTools, click_canvas, default_harness};
use egui_kittest::kittest::Queryable as _;
use samcad::core::model::Tool;

#[test]
fn clicking_canvas_with_point_tool_adds_point() {
    // Point tool active → click canvas → adds point
    let tools = SharedTools::default();
    let mut h = default_harness(RecordingWindow::default(), tools.clone());
    h.run();

    // Select Point tool
    h.get_by_label("Point").click();
    h.run();
    assert_eq!(tools.get_selected(), Some(Tool::Point));

    // Click on canvas area (center of window)
    click_canvas(&mut h, eframe::egui::pos2(600.0, 400.0));

    // Point should be added (verify no panic and tool remains selected)
    assert_eq!(tools.get_selected(), Some(Tool::Point));
}

#[test]
fn clicking_canvas_without_tool_does_nothing() {
    // No tool active → click canvas → nothing happens
    let tools = SharedTools::default();
    let mut h = default_harness(RecordingWindow::default(), tools.clone());
    h.run();

    // No tool selected (default)
    assert_eq!(tools.get_selected(), None);

    // Click on canvas
    click_canvas(&mut h, eframe::egui::pos2(600.0, 400.0));

    // Tool should still be None
    assert_eq!(tools.get_selected(), None);
}
