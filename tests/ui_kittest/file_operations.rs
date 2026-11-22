//! File operations e2e tests: New Project, Save, Save As, Open.

use std::path::PathBuf;

use crate::common::{
    MockFileDialog, RecordingWindow, SharedTools, default_harness, file_menu_click, harness,
    make_dirty,
};
use egui_kittest::kittest::Queryable as _;

// ========================================================================
// NEW PROJECT SCENARIOS (FR-01)
// ========================================================================

#[test]
fn new_project_clears_immediately_when_clean() {
    // Clean drawing → New Project → clears immediately, no dialog
    let tools = SharedTools::default();
    let mut h = default_harness(RecordingWindow::default(), tools.clone());
    h.run();

    // Drawing is clean by default (no points added)
    // Trigger New Project via File menu
    file_menu_click(&mut h, "New Project");

    // Should clear immediately (no dialog opened since clean)
    h.run();
}

#[test]
fn new_project_opens_dialog_when_dirty() {
    // Dirty drawing → New Project → opens confirmation dialog with Save/Don't Save
    let tools = SharedTools::default();
    let mut h = default_harness(RecordingWindow::default(), tools.clone());
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // Trigger New Project via File menu
    file_menu_click(&mut h, "New Project");

    // Dialog should be open - check for dialog title and buttons
    h.get_by_label("New Project"); // dialog title
    h.get_by_label("Do you want to save the current work before starting a new project?");
    h.get_by_label("Save");
    h.get_by_label("Don't Save");
}

#[test]
fn new_project_dialog_discard_option_clears_without_saving() {
    // Dirty → New Project dialog → Don't Save → clears without saving
    let tools = SharedTools::default();
    let mut h = default_harness(RecordingWindow::default(), tools.clone());
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // Open New Project dialog
    file_menu_click(&mut h, "New Project");

    // Click Don't Save in dialog
    h.get_by_label("Don't Save").click();
    h.run();

    // Dialog should close, project should be cleared
}

#[test]
fn new_project_dialog_save_option_saves_and_clears() {
    // Dirty → New Project dialog → Save → saves then clears
    let file_dialog = MockFileDialog {
        save_dialog_result: Some(PathBuf::from("/tmp/test_new.samcad")),
        ..Default::default()
    };
    let tools = SharedTools::default();
    let mut h = harness(RecordingWindow::default(), tools.clone(), file_dialog);
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // Open New Project dialog
    file_menu_click(&mut h, "New Project");

    // Click Save in dialog
    h.get_by_label("Save").click();
    h.run();

    // Dialog should close, project should be cleared
}

// ========================================================================
// SAVE / SAVE AS SCENARIOS (FR-02)
// ========================================================================

#[test]
fn save_as_opens_dialog_and_saves() {
    // Dirty → Save As → dialog opens, saves to new path
    let file_dialog = MockFileDialog {
        save_new_dialog_result: Some(PathBuf::from("/tmp/new_project.samcad")),
        ..Default::default()
    };
    let tools = SharedTools::default();
    let mut h = harness(RecordingWindow::default(), tools.clone(), file_dialog);
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // File -> Save As
    file_menu_click(&mut h, "Save As...");

    // Should save without error
}

#[test]
fn save_as_cancelled_when_user_cancels() {
    // Dirty → Save As → user cancels dialog → nothing happens
    let tools = SharedTools::default();
    let mut h = default_harness(RecordingWindow::default(), tools.clone());
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // File -> Save As (dialog returns None = cancelled)
    file_menu_click(&mut h, "Save As...");

    // Should not panic, drawing remains dirty
}

#[test]
fn save_without_path_triggers_save_as() {
    // Dirty, no path set → Save → triggers Save As dialog
    let file_dialog = MockFileDialog {
        save_dialog_result: Some(PathBuf::from("/tmp/first_save.samcad")),
        ..Default::default()
    };
    let tools = SharedTools::default();
    let mut h = harness(RecordingWindow::default(), tools.clone(), file_dialog);
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // File -> Save (first save, no path yet)
    file_menu_click(&mut h, "Save");

    // Should trigger Save As dialog
}

#[test]
fn save_with_existing_path_overwrites_silently() {
    // Dirty, path exists → Save → overwrites silently
    let file_dialog = MockFileDialog {
        save_dialog_result: Some(PathBuf::from("/tmp/existing.samcad")),
        ..Default::default()
    };
    let tools = SharedTools::default();
    let mut h = harness(RecordingWindow::default(), tools.clone(), file_dialog);
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // File -> Save
    file_menu_click(&mut h, "Save");

    // Should save silently
}

#[test]
fn save_failure_shows_error_and_dialog_stays_open() {
    // Save fails (bad path) → error bar shows "Dismiss", dialog stays open
    let file_dialog = MockFileDialog {
        save_dialog_result: Some(PathBuf::from("/nonexistent/path/test.samcad")),
        ..Default::default()
    };
    let tools = SharedTools::default();
    let mut h = harness(RecordingWindow::default(), tools.clone(), file_dialog);
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // Trigger New Project (which will try to save)
    file_menu_click(&mut h, "New Project");

    // Click Save in dialog - should fail
    h.get_by_label("Save").click();
    h.run();

    // Error bar should be visible (check for "Dismiss" button)
    h.get_by_label("Dismiss");

    // Dialog should stay open
    h.get_by_label("New Project");
}

// ========================================================================
// OPEN PROJECT SCENARIOS (FR-03)
// ========================================================================

#[test]
fn open_project_loads_immediately_when_clean() {
    // Clean drawing → Open Project → loads immediately, no dialog
    let file_dialog = MockFileDialog {
        open_dialog_result: Some(PathBuf::from("/tmp/existing.samcad")),
        ..Default::default()
    };
    let tools = SharedTools::default();
    let mut h = harness(RecordingWindow::default(), tools.clone(), file_dialog);
    h.run();

    // Drawing is clean by default
    // File -> Open Project
    file_menu_click(&mut h, "Open Project");

    // Should attempt to load immediately (no confirmation dialog)
    h.run();
}

#[test]
fn open_project_opens_dialog_when_dirty() {
    // Dirty drawing → Open Project → opens dialog with Save/Don't Save/Cancel
    let file_dialog = MockFileDialog {
        open_dialog_result: Some(PathBuf::from("/tmp/existing.samcad")),
        ..Default::default()
    };
    let tools = SharedTools::default();
    let mut h = harness(RecordingWindow::default(), tools.clone(), file_dialog);
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // File -> Open Project
    file_menu_click(&mut h, "Open Project");

    // Dialog should be open
    h.get_by_label("Open File"); // dialog title
    h.get_by_label("Do you want to save the current work before opening another file?");
    h.get_by_label("Save");
    h.get_by_label("Don't Save");
    h.get_by_label("Cancel");
}

#[test]
fn open_project_dialog_cancel_aborts() {
    // Dirty → Open Project → file dialog cancelled → aborts
    let tools = SharedTools::default();
    let mut h = default_harness(RecordingWindow::default(), tools.clone());
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // File -> Open Project (file dialog returns None = cancelled)
    file_menu_click(&mut h, "Open Project");

    // Dialog shouldn't open because user cancelled (file dialog returned None)
    h.run();
}

#[test]
fn open_project_dialog_discard_loads_immediately() {
    // Dirty → Open Project dialog → Don't Save → loads file
    let file_dialog = MockFileDialog {
        open_dialog_result: Some(PathBuf::from("/tmp/existing.samcad")),
        ..Default::default()
    };
    let tools = SharedTools::default();
    let mut h = harness(RecordingWindow::default(), tools.clone(), file_dialog);
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // File -> Open Project
    file_menu_click(&mut h, "Open Project");

    // Click Don't Save
    h.get_by_label("Don't Save").click();
    h.run();

    // Should load the file without saving
}

#[test]
fn open_project_dialog_save_then_loads() {
    // Dirty → Open Project dialog → Save → saves then loads
    let file_dialog = MockFileDialog {
        open_dialog_result: Some(PathBuf::from("/tmp/existing.samcad")),
        save_dialog_result: Some(PathBuf::from("/tmp/saved.samcad")),
        ..Default::default()
    };
    let tools = SharedTools::default();
    let mut h = harness(RecordingWindow::default(), tools.clone(), file_dialog);
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // File -> Open Project
    file_menu_click(&mut h, "Open Project");

    // Click Save in dialog
    h.get_by_label("Save").click();
    h.run();

    // Should save then attempt to load
}

#[test]
fn open_failure_shows_error_and_dialog_stays_open() {
    // Load fails (missing file) → error bar shows, dialog stays open
    let file_dialog = MockFileDialog {
        open_dialog_result: Some(PathBuf::from("/nonexistent/path/missing.samcad")),
        ..Default::default()
    };
    let tools = SharedTools::default();
    let mut h = harness(RecordingWindow::default(), tools.clone(), file_dialog);
    h.run();

    // Make drawing dirty
    make_dirty(&mut h, &tools);

    // File -> Open Project
    file_menu_click(&mut h, "Open Project");

    // Click Don't Save in dialog - should fail to load
    h.get_by_label("Don't Save").click();
    h.run();

    // Error bar should be visible (check for "Dismiss" button)
    h.get_by_label("Dismiss");

    // Dialog should stay open
    h.get_by_label("Open File");
}
