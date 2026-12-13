# Code Quality Assessment

## Test Coverage

- **Overall**: Strong for the implemented scope. CI enforces an **80% production-line** threshold via `cargo llvm-cov` + `scripts/coverage_gate.py`; inline `#[cfg(test)]` modules are excluded from the denominator, and only `src/main.rs` is out of scope. The exact current percentage was **not measured** during this read-only analysis.
- **Unit Tests**: Present throughout `src/` — domain (`document`, `command`, `format`, `machine`), application (`drawing` via adapters, `tool`, `window`, `save`, `load`), presentation (camera, snapping, click actions, palette, main bar, dialogs), and adapters (config, env parser, theme, cursor, bars, panel, dialogs, canvas, window bridge, app). Several use fakes (`MemFS`, `RecordingWindow`, `MockFileDialog`).
- **Integration / E2E Tests**: `tests/ui_kittest.rs` drives the real egui widget tree headlessly with `egui_kittest` across six functional areas: canvas, palette, main bar, dialogs, keyboard, file operations.
- **Count**: 137 `#[test]` functions across 38 source files and 8 test files.

## Code Quality Indicators

- **Linting**: Configured. CI runs `cargo clippy --all-targets --locked -- -D warnings`; `cargo fmt --all --check` is also enforced. No `clippy.toml` or per-lint configuration found.
- **Code Style**: Consistent. Module-level `//!` docs on every layer, `///` docs on public items, small focused modules, no `unsafe` code observed.
- **Documentation**: Good. Architecture and layering are explained in `lib.rs`, layer modules, and README; public APIs have doc comments. README is partially stale (see Technical Debt).
- **Error handling**: Typed errors (`SaveError`, `LoadError`) with `thiserror`; UI surfaces failures in an error bar and keeps confirmation dialogs open for retry. Panics are essentially absent from production paths (an `unreachable!` guards a provably terminating loop in `unique_path`).

## Technical Debt

| # | Issue | Location |
|---|---|---|
| 1 | **Tools without behaviour.** `Line`, `Circle`, `Rectangle`, `Arc` are selectable but `click_action` returns `None`, so selecting them does nothing. This is the gap the current feature request addresses. | `presentation/canvas.rs` (`click_action`), `core/model.rs` |
| 2 | **Duplicated `FileSystem` traits.** `load.rs` and `save.rs` each define a trait named `FileSystem` with a different method. Callers must import aliases (`StdFileSystem as LoadStdFileSystem`). | `application/load.rs`, `application/save.rs`, `adapters/ui/app.rs` |
| 3 | **Dead current-path state in `SaveController`.** The UI recreates `SaveController` on every save and tracks `current_path` itself, so `SaveUseCase::current_path` and the controller's `RefCell<Option<PathBuf>>` are never consulted by the app. | `application/save.rs`, `adapters/ui/app.rs` (`save_to`) |
| 4 | **Unused configuration field.** `GraphicsConfig::selection_color` is parsed, defaulted, and tested, but never read by any renderer. | `adapters/config/mod.rs` |
| 5 | **`DocumentData.version` is written but never validated on load.** Only `SamcadFile::samcad_version` is checked, so a document-schema mismatch would be silently accepted. | `application/load.rs`, `core/format.rs` |
| 6 | **Layer inversion.** `application` depends on `presentation::canvas::Camera`, although the documented rule is that dependencies point inwards only. `Camera` is effectively shared model state living in the presentation layer. | `application/save.rs`, `application/load.rs`, `presentation/canvas.rs` |
| 7 | **`LoadUseCase::open` is a stub** that always returns `Ok(None)`; the real dialog behaviour lives in the UI adapter, so the trait method is misleading. | `application/load.rs` |
| 8 | **Export is a no-op** menu entry that silently does nothing. | `presentation/main_bar.rs`, `adapters/ui/app.rs` |
| 9 | **O(n) dirty check every frame.** `is_dirty()` compares the full point vector to the saved baseline, and the frame loop calls it for the title asterisk. Acceptable now; will matter for large drawings. | `application/drawing.rs`, `adapters/ui/app.rs` |
| 10 | **`DrawingController::clear` leaves the saved baseline untouched.** Correctness currently depends on the caller (`SamcadApp::clear_project`) invoking `mark_saved()` immediately afterwards. | `application/drawing.rs`, `adapters/ui/app.rs` |
| 11 | **Stale README.** It still describes a dynamic floating bar that no longer exists, lists only three File entries, and says "there is no file persistence or database yet" although save/load are implemented. | `README.md` |
| 12 | **Index-based point commands are fragile.** `AddPointCommand` records a positional index; any future operation that reorders or removes points outside the command history would corrupt undo. | `core/command.rs` |
| 13 | **No pinned toolchain file.** Edition 2024 requires Rust ≥ 1.85; locally that is satisfied, but a `rust-toolchain.toml` would make builds reproducible. | repository root |
| 14 | **Legacy requirement material retained.** `requirements_legacy/` and parts of `docs/` overlap with the current workflow and may confuse readers. | `requirements_legacy/` |

## Patterns and Anti-patterns

### Good Patterns

- **Hexagonal architecture** with explicit driving/driven ports; the domain imports no UI or I/O crate.
- **Command pattern** for uniform, testable undo/redo.
- **Pure view-model functions** in `presentation` allow GUI-free testing of product decisions.
- **Dependency injection through generics** (`SamcadApp<T, C, D, F>`, `SaveController<FS>`, `LoadController<FS>`) with fakes in tests.
- **Interior mutability** (`Cell`, `RefCell`) keeps driving ports read-only without leaking mutability into the UI.
- **Allocation-free painting and traversal** via `for_each_point`; viewport culling avoids painting off-screen entities.
- **Guard functions** in the load path: legacy-format detection, version check, path safety for file dialogs.
- **Consistent CI gates**: fmt, clippy `-D warnings`, build, tests, coverage, e2e.

### Anti-patterns

- **Duplicate abstractions with the same name** (`FileSystem` in load and save) forcing import aliases.
- **Dead code kept alive by tests**: `current_path` in `SaveController`, `selection_color`, `LoadUseCase::open`.
- **Silent no-op UI**: the Export entry.
- **Responsibility leakage across layers**: `Camera` used by application use cases while defined in presentation.
- **Implicit caller contract**: `clear()` requires a follow-up `mark_saved()` to avoid a false dirty state.
- **Documentation drift**: README describes behaviour that has been removed or added since it was written.
