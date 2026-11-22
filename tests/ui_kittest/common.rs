//! Shared test infrastructure for e2e tests.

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

/// File dialog stub that can return pre-configured paths for testing.
#[derive(Default, Clone)]
pub struct MockFileDialog {
    pub save_dialog_result: Option<PathBuf>,
    pub save_new_dialog_result: Option<PathBuf>,
    pub open_dialog_result: Option<PathBuf>,
}

impl FileDialog for MockFileDialog {
    fn save_dialog(&self, _default_name: &str) -> Option<PathBuf> {
        self.save_dialog_result.clone()
    }

    fn save_new_dialog(&self, _default_name: &str) -> Option<PathBuf> {
        self.save_new_dialog_result.clone()
    }

    fn open_dialog(&self) -> Option<PathBuf> {
        self.open_dialog_result.clone()
    }
}

/// Window port that records the commands the UI sends.
#[derive(Clone, Default)]
pub struct RecordingWindow {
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

impl RecordingWindow {
    pub fn calls(&self) -> Vec<&'static str> {
        self.calls.borrow().clone()
    }
}

/// Tool port that records the selection made through the palette.
#[derive(Clone, Default)]
pub struct SharedTools {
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

impl SharedTools {
    /// Get the currently selected tool for test assertions.
    pub fn get_selected(&self) -> Option<Tool> {
        *self.selected.borrow()
    }
}

/// Type alias for the test app with our test doubles.
pub type TestApp = SamcadApp<RecordingWindow, SharedTools, DrawingController, MockFileDialog>;

/// Creates a harness with the given window and tools, using a mock file dialog
/// that returns the provided paths when dialogs are invoked.
pub fn harness(
    window: RecordingWindow,
    tools: SharedTools,
    file_dialog: MockFileDialog,
) -> Harness<'static, TestApp> {
    let (_actions, bridge) = WindowActionAdapter::channel();

    Harness::builder()
        .with_size(eframe::egui::vec2(1200.0, 800.0))
        .with_context_setup(egui_extras::install_image_loaders)
        .build_eframe(move |cc| {
            SamcadApp::new(
                cc,
                window,
                tools,
                DrawingController::new(),
                bridge,
                file_dialog,
            )
        })
}

/// Creates a harness with a default mock file dialog (all None = user cancels).
pub fn default_harness(window: RecordingWindow, tools: SharedTools) -> Harness<'static, TestApp> {
    harness(window, tools, MockFileDialog::default())
}

/// Helper to click at a position on the canvas.
pub fn click_canvas(h: &mut Harness<'_, TestApp>, pos: eframe::egui::Pos2) {
    // Press
    h.event(eframe::egui::Event::PointerButton {
        pos,
        button: eframe::egui::PointerButton::Primary,
        pressed: true,
        modifiers: eframe::egui::Modifiers::default(),
    });
    h.run();
    // Release
    h.event(eframe::egui::Event::PointerButton {
        pos,
        button: eframe::egui::PointerButton::Primary,
        pressed: false,
        modifiers: eframe::egui::Modifiers::default(),
    });
    h.run();
}

/// Helper to make the drawing dirty by adding a point.
pub fn make_dirty(h: &mut Harness<'_, TestApp>, tools: &SharedTools) {
    h.get_by_label("Point").click();
    h.run();
    assert_eq!(*tools.selected.borrow(), Some(Tool::Point));
    click_canvas(h, eframe::egui::pos2(600.0, 400.0));
    assert_eq!(*tools.selected.borrow(), Some(Tool::Point));
}

/// Helper to open File menu and click a menu item.
pub fn file_menu_click(h: &mut Harness<'_, TestApp>, item: &str) {
    h.get_by_label("File").click();
    h.run();
    h.get_by_label(item).click();
    h.run();
}
