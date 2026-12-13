# Code Structure

## Build System

- **Type**: Cargo (Rust 2024 edition), with `cargo-make` task runner.
- **Configuration**:
  - `Cargo.toml` — package `samcad` 0.1.0, binary + library, dependencies and dev-dependencies.
  - `Makefile.toml` — tasks `full` (fmt check, clippy `-D warnings`, build, test, coverage), `ci`, `cov` (llvm-cov + 80% gate), `e2e` (`cargo test --test ui_kittest`).
  - `.github/workflows/ci.yml` — three jobs: build-and-test, coverage gate, e2e.
  - `rust-toolchain` not pinned; CI uses stable.
- **Layout**: one crate with a library (`src/lib.rs`) and a thin binary (`src/main.rs`), four layers as modules, plus an integration-test directory (`tests/ui_kittest.rs` + `tests/ui_kittest/`).

## Module Hierarchy

```mermaid
flowchart TD
    LIB["lib.rs"]
    LIB --> CORE["core"]
    LIB --> APP["application"]
    LIB --> PRES["presentation"]
    LIB --> ADP["adapters"]

    CORE --> C_DOC["document"]
    CORE --> C_CMD["command"]
    CORE --> C_MODEL["model"]
    CORE --> C_PORTS["ports"]
    CORE --> C_FMT["format"]
    CORE --> C_MACH["machine"]

    APP --> A_DRAW["drawing"]
    APP --> A_TOOL["tool"]
    APP --> A_WIN["window"]
    APP --> A_SAVE["save"]
    APP --> A_LOAD["load"]

    PRES --> P_CANVAS["canvas"]
    PRES --> P_COMP["component"]
    PRES --> P_PALETTE["palette"]
    PRES --> P_BAR["main_bar"]
    PRES --> P_DIALOG["dialog"]
    PRES --> P_NEW["new_project"]
    PRES --> P_OPEN["open_project"]

    ADP --> AD_UI["ui: app, canvas, main_bar, tool_panel, dialog, theme, cursor, file_dialog"]
    ADP --> AD_WIN["window"]
    ADP --> AD_CFG["config"]
    ADP --> AD_UTIL["util: env_parser"]
```

## Key Classes/Modules

```mermaid
classDiagram
    class Document {
        -Vec~Point~ points
        +add_point(Point)
        +remove_point(usize) Option~Point~
        +insert_point(usize, Point)
        +points() &[Point]
        +to_data() DocumentData
        +from_data(DocumentData) Document
    }
    class Point {
        +f64 x
        +f64 y
    }
    class Command {
        <<trait>>
        +execute(Document)
        +undo(Document)
    }
    class CommandHistory {
        -undo_stack
        -redo_stack
        +execute(Box~Command~, Document)
        +undo(Document) bool
        +redo(Document) bool
        +can_undo() bool
        +can_redo() bool
        +clear()
    }
    class AddPointCommand {
        -Point point
        -usize index
        +new(Point) AddPointCommand
    }
    class Camera {
        -Point origin
        -f32 zoom
        +screen_to_world(f32, f32) Point
        +world_to_screen(&Point) ScreenPoint
        +zoom_around(f32, f32, f32)
        +pan_by(f32, f32)
        +to_data() CameraData
        +from_data(CameraData) Camera
    }
    class DrawingUseCase {
        <<trait>>
        +add_point(Point)
        +for_each_point(visit)
        +clear()
        +replace_document(Document)
        +undo() bool
        +redo() bool
        +is_dirty() bool
        +mark_saved()
        +can_undo() bool
        +can_redo() bool
    }
    class DrawingController {
        -document
        -history
        -saved_points
    }
    class ToolUseCase {
        <<trait>>
        +select(Tool)
        +deselect()
        +selected() Option~Tool~
    }
    class ToolController {
        -selected
    }
    class WindowUseCase {
        <<trait>>
        +minimize()
        +close()
    }
    class WindowActions {
        <<trait>>
        +minimize()
        +close()
    }
    class WindowController {
        -A actions
    }
    class SaveUseCase {
        <<trait>>
        +save(drawing, camera)
        +save_as(path, drawing, camera)
        +current_path() Option~PathBuf~
    }
    class LoadUseCase {
        <<trait>>
        +load(path) LoadResult
        +open() Option~LoadResult~
    }
    class SamcadApp {
        +new(...)
        +ui(...)
    }
    class Tool {
        <<enumeration>>
        Point
        Line
        Circle
        Rectangle
        Arc
    }

    Document *-- Point
    CommandHistory o-- Command
    Command <|.. AddPointCommand
    DrawingUseCase <|.. DrawingController
    ToolUseCase <|.. ToolController
    WindowUseCase <|.. WindowController
    WindowActions <|.. WindowActionAdapter
    SaveUseCase <|.. SaveController
    LoadUseCase <|.. LoadController
    DrawingController *-- Document
    DrawingController *-- CommandHistory
    Camera *-- Point
    AddPointCommand --> Point
    SamcadApp --> ToolUseCase
    SamcadApp --> DrawingUseCase
    SamcadApp --> WindowUseCase
    SamcadApp --> Camera
```

## Existing Files Inventory

These are the candidates for modification in this brownfield project.

### Root

- `src/lib.rs` — crate root; documents and exposes the four layers.
- `src/main.rs` — composition root; wires adapters/use cases and launches eframe.

### `core` (domain, 495 lines)

- `src/core/mod.rs` — layer declaration; states the no-egui/no-I/O rule.
- `src/core/ports.rs` — driving ports (`WindowUseCase`, `ToolUseCase`, `DrawingUseCase`) and driven port (`WindowActions`).
- `src/core/document.rs` — `Point` and `Document` entities, conversion to/from `DocumentData`.
- `src/core/command.rs` — `Command` trait, `CommandHistory`, `AddPointCommand`.
- `src/core/model.rs` — `Tool` enum and `Tool::ALL`.
- `src/core/format.rs` — `.samcad` schema: `SamcadFile`, `MachineInfo`, `DocumentData`, `PointData`, `CameraData`, version constants.
- `src/core/machine.rs` — collects hostname and primary IPv4 for file metadata.

### `application` (use cases, 694 lines)

- `src/application/mod.rs` — module declarations.
- `src/application/drawing.rs` — `DrawingController`: document, undo/redo, dirty baseline, load replacement.
- `src/application/tool.rs` — `ToolController`: active tool in a `Cell`.
- `src/application/window.rs` — `WindowController`: forwards minimize/close to `WindowActions`.
- `src/application/save.rs` — `SaveController`, `SaveUseCase`, `SaveError`, `FileSystem`/`StdFileSystem`; serializes document + camera + metadata.
- `src/application/load.rs` — `LoadController`, `LoadUseCase`, `LoadResult`, `LoadError`, `FileSystem`/`StdFileSystem`; validates versions and detects the legacy encrypted format.

### `presentation` (product decisions, 814 lines)

- `src/presentation/mod.rs` — layer declaration; no egui allowed.
- `src/presentation/canvas.rs` — `Camera` (zoom/pan/transforms), `click_action`, `SnapTarget`, `find_snap_target`, `SNAP_RADIUS_PX`, `CanvasAction`.
- `src/presentation/component.rs` — `IconId`, `MenuAction`, `MenuItem`, `WindowButton`, `Component`.
- `src/presentation/palette.rs` — palette component list from the selected tool.
- `src/presentation/main_bar.rs` — `MainBarModel` and `view_model` (title, document title, File menu).
- `src/presentation/dialog.rs` — generic `DialogModel`, `DialogButton`, `DialogState`.
- `src/presentation/new_project.rs` — new-project dialog model and choices.
- `src/presentation/open_project.rs` — open-project dialog model and choices.

### `adapters` (frameworks, 3,149 lines)

- `src/adapters/mod.rs` — module declarations.
- `src/adapters/config/mod.rs` — `AdapterConfig`, `GraphicsConfig`, `load_config`, `read_config_from`; reads `config/samcad.env`.
- `src/adapters/util/mod.rs` — utility module list.
- `src/adapters/util/env_parser.rs` — `KEY=VALUE` parser and RGBA colour parser.
- `src/adapters/window.rs` — `WindowActionAdapter` + `WindowActionBridge`; mpsc channel to egui viewport commands.
- `src/adapters/ui/mod.rs` — UI adapter module list; re-exports `SamcadApp`, `native_options`.
- `src/adapters/ui/app.rs` — `SamcadApp`: frame loop, keyboard shortcuts, menus, dialogs, save/load orchestration, error bar, generic over the four ports.
- `src/adapters/ui/canvas.rs` — paints points, handles zoom/pan/snap/click, paints snap indicator, custom cursor.
- `src/adapters/ui/cursor.rs` — embedded 68×68 RGBA crosshair cursor, cached in `OnceLock`.
- `src/adapters/ui/dialog.rs` — generic egui `Modal` renderer over `DialogModel`/`DialogState`.
- `src/adapters/ui/file_dialog.rs` — `FileDialog` trait, zenity-backed implementation, `.samcad` extension coercion, unique-path logic, mock used by tests.
- `src/adapters/ui/main_bar.rs` — renders File menu, document title, app title, window buttons.
- `src/adapters/ui/test_support.rs` — headless `Harness`, recording window, shared tools, point helpers (`cfg(test)`).
- `src/adapters/ui/theme.rs` — egui metrics and icon-to-SVG mapping.
- `src/adapters/ui/tool_panel.rs` — left palette renderer.

### Assets and configuration

- `src/adapters/ui/icons/*.svg` — five tool icons.
- `src/adapters/ui/icons/cursor_crosshair.rgba` / `.png` — cursor bitmap and source image.
- `config/samcad.env` — active graphics configuration.
- `config/samcad.env.template` — documented configuration template.
- `scripts/coverage_gate.py` — parses lcov and enforces the 80% production-line threshold.

### Tests (8 files)

- `tests/ui_kittest.rs` — integration-test crate root; declares the modules below.
- `tests/ui_kittest/common.rs` — shared harness, recording window, click helpers.
- `tests/ui_kittest/canvas.rs` — drawing entities, point tool, click handling.
- `tests/ui_kittest/dialogs.rs` — new-project/open-project confirmation behaviour.
- `tests/ui_kittest/file_operations.rs` — New/Save/Save As/Open.
- `tests/ui_kittest/keyboard.rs` — keyboard shortcuts.
- `tests/ui_kittest/main_bar.rs` — title, File menu, window controls.
- `tests/ui_kittest/palette.rs` — tool buttons, selection, tooltips.

### Documentation and historical material

- `README.md` — product/architecture description (partly stale: describes an earlier dynamic bar and says there is no persistence).
- `requirements_legacy/` — previous requirement set, stories and technical docs, retained for reference; not used by the current workflow.
- `docs/line-creation/requirements.md` — current feature request.

## Design Patterns

### Hexagonal architecture (ports and adapters)
- **Location**: whole crate; `core/ports.rs` defines the boundary.
- **Purpose**: Keep domain and use cases independent of egui, the file system, and the OS.
- **Implementation**: Driving ports are implemented by application controllers and called by the UI adapter. The driven port `WindowActions` is implemented by `adapters/window.rs`.

### Command pattern
- **Location**: `core/command.rs`.
- **Purpose**: Uniform, reversible document mutations.
- **Implementation**: `Box<dyn Command>` stored in undo/redo stacks; `CommandHistory::execute` clears the redo stack.

### Model–view–view-model in presentation
- **Location**: `presentation/*` producing `Component`, `MainBarModel`, `DialogModel`.
- **Purpose**: Test product decisions without a GUI.
- **Implementation**: Adapters only map view models to egui widgets.

### Dependency injection / generics at the composition root
- **Location**: `SamcadApp<T, C, D, F>`, `SaveController<FS>`, `LoadController<FS>`, `WindowController<A>`.
- **Purpose**: Testability with fakes (`MockFileDialog`, `RecordingWindow`, `MemFS`).
- **Implementation**: Trait bounds on constructor parameters; concrete types chosen in `main.rs`.

### Interior mutability for read-only ports
- **Location**: `DrawingController`, `ToolController`, `SaveController`.
- **Purpose**: Driving ports take `&self`, matching UI call sites.
- **Implementation**: `RefCell`, `Cell`.

### Builder-style view model functions
- **Location**: `presentation/main_bar.rs`, `presentation/palette.rs`, `presentation/*_project.rs`.
- **Purpose**: Pure functions from state to render-ready data.

## Critical Dependencies

### `eframe` / `egui`
- **Version**: 0.37.
- **Usage**: everything in `adapters/ui`, plus `egui::Color32` in `adapters/config` and `adapters/util`.
- **Purpose**: native window, input, painting, modal dialogs, viewport commands.

### `egui_extras`
- **Version**: 0.37, `svg` feature.
- **Usage**: `install_image_loaders`, SVG rasterization for palette icons.
- **Purpose**: render vector icons.

### `serde` + `serde_json`
- **Version**: 1.0.
- **Usage**: `core/format.rs` derives; save/load controllers serialize/deserialize.
- **Purpose**: native `.samcad` JSON format.

### `time`
- **Version**: 0.3, `formatting` feature.
- **Usage**: `application/save.rs` writes `saved_at` in RFC 3339.
- **Purpose**: human-readable save timestamp.

### `gethostname` + `local-ip-address`
- **Version**: 0.4 / 0.3.
- **Usage**: `core/machine.rs`.
- **Purpose**: embed machine identity in saved files.

### `thiserror`
- **Version**: 1.0.
- **Usage**: `LoadError`, `SaveError`.
- **Purpose**: typed error enums with `Display`.

### `egui_kittest` + `tempfile`
- **Version**: 0.37 / 3.
- **Usage**: tests only.
- **Purpose**: headless widget-tree testing and temporary files.
