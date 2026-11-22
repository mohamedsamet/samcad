//! End-to-end UI tests for SamCAD, driven through the real egui/widget tree
//! with `egui_kittest` (AccessKit based queries and simulated input).
//!
//! These tests run headlessly with plain `cargo test --test ui_kittest`;
//! no MCP server or browser automation is involved.

#[path = "ui_kittest/canvas.rs"]
mod canvas;
#[path = "ui_kittest/common.rs"]
mod common;
#[path = "ui_kittest/dialogs.rs"]
mod dialogs;
#[path = "ui_kittest/file_operations.rs"]
mod file_operations;
#[path = "ui_kittest/keyboard.rs"]
mod keyboard;
#[path = "ui_kittest/main_bar.rs"]
mod main_bar;
#[path = "ui_kittest/palette.rs"]
mod palette;
