//! End-to-end UI tests for SamCAD, driven through the real egui/widget tree
//! with `egui_kittest` (AccessKit based queries and simulated input).
//!
//! These tests run headlessly with plain `cargo test --test ui_kittest`;
//! no MCP server or browser automation is involved.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;

use samcad::adapters::ui::SamcadApp;
use samcad::adapters::ui::file_dialog::FileDialog;
use samcad::adapters::window::WindowActionAdapter;
use samcad::application::drawing::DrawingController;
use samcad::core::model::Tool;
use samcad::core::ports::{ToolUseCase, WindowUseCase};

/// File dialog stub: no native dialogs are opened during tests.
struct NoFileDialog;

impl FileDialog for NoFileDialog {
    fn save_dialog(&self, _default_name: &str) -> Option<PathBuf> {
        None
    }

    fn save_new_dialog(&self, _default_name: &str) -> Option<PathBuf> {
        None
    }

    fn open_dialog(&self) -> Option<PathBuf> {
        None
    }
}

/// Window port that records the commands the UI sends.
#[derive(Clone, Default)]
struct RecordingWindow {
    calls: Rc<RefCell<Vec<&'static str>>>,
}

impl WindowUseCase for RecordingWindow {
    fn minimize(&self) {
        self.calls.borrow_mut().push("minimize");
    }

    fn close(&self) {
        self.calls.borrow_mut().push("close");
    }
}

/// Tool port that records the selection made through the palette.
#[derive(Clone, Default)]
struct SharedTools {
    selected: Rc<RefCell<Option<Tool>>>,
}

impl ToolUseCase for SharedTools {
    fn select(&self, tool: Tool) {
        *self.selected.borrow_mut() = Some(tool);
    }

    fn deselect(&self) {
        *self.selected.borrow_mut() = None;
    }

    fn selected(&self) -> Option<Tool> {
        *self.selected.borrow()
    }
}

type TestApp = SamcadApp<RecordingWindow, SharedTools, DrawingController, NoFileDialog>;

fn harness(window: RecordingWindow, tools: SharedTools) -> Harness<'static, TestApp> {
    let (_actions, bridge) = WindowActionAdapter::channel();

    Harness::builder()
        .with_size(eframe::egui::vec2(1200.0, 800.0))
        .with_context_setup(|ctx| egui_extras::install_image_loaders(ctx))
        .build_eframe(move |cc| {
            SamcadApp::new(
                cc,
                window,
                tools,
                DrawingController::new(),
                bridge,
                NoFileDialog,
            )
        })
}

#[test]
fn main_bar_renders_app_title_and_file_menu() {
    let mut harness = harness(RecordingWindow::default(), SharedTools::default());
    harness.run();

    let expected_title = format!("SamCad v{}", env!("CARGO_PKG_VERSION"));
    harness.get_by_label(&expected_title);
    harness.get_by_label("File");
}

#[test]
fn clicking_a_palette_button_selects_its_tool() {
    let tools = SharedTools::default();
    let mut harness = harness(RecordingWindow::default(), tools.clone());

    harness.get_by_label("Circle").click();
    harness.run();

    assert_eq!(*tools.selected.borrow(), Some(Tool::Circle));
}

#[test]
fn escape_key_clears_the_selected_tool() {
    let tools = SharedTools::default();
    let mut harness = harness(RecordingWindow::default(), tools.clone());

    harness.get_by_label("Line").click();
    harness.run();
    assert_eq!(*tools.selected.borrow(), Some(Tool::Line));

    harness.key_press(eframe::egui::Key::Escape);
    harness.run();

    assert_eq!(*tools.selected.borrow(), None);
}

#[test]
fn window_close_button_sends_the_close_action() {
    let window = RecordingWindow::default();
    let mut harness = harness(window.clone(), SharedTools::default());
    harness.run();

    // The window buttons render glyphs; their accessible label is the glyph,
    // not the hover tooltip.
    harness.get_by_label("×").click();
    harness.run();

    assert_eq!(*window.calls.borrow(), ["close"]);
}
