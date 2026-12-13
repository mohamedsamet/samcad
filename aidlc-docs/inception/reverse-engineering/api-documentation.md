# API Documentation

SamCAD exposes no REST, GraphQL, or network API. Its interfaces are internal Rust traits (ports), application use cases, and the on-disk file format.

## REST APIs

None. The application is a local desktop tool.

## Internal APIs

### Driving port: `WindowUseCase`
- **Methods**:
  - `minimize(&self)`
  - `close(&self)`
- **Parameters**: none.
- **Return type**: none.
- **Implemented by**: `WindowController<A: WindowActions>`.
- **Called by**: `adapters/ui/main_bar.rs` when the user clicks `−` or `×`.

### Driving port: `ToolUseCase`
- **Methods**:
  - `select(&self, tool: Tool)`
  - `deselect(&self)`
  - `selected(&self) -> Option<Tool>`
- **Parameters**: the `Tool` variant to activate.
- **Return type**: currently selected tool, or `None`.
- **Implemented by**: `ToolController` (`Cell<Option<Tool>>`).
- **Called by**: tool panel on click, Esc handler, canvas pan logic, `click_action`.

### Driving port: `DrawingUseCase`
- **Methods**:
  - `add_point(&self, point: Point)` — append through `AddPointCommand`.
  - `for_each_point(&self, visit: &mut dyn FnMut(&Point))` — allocation-free traversal used by painting, snapping, saving, and dirty checks.
  - `clear(&self)` — empty document, clear history.
  - `replace_document(&self, document: Document)` — set a new document and baseline, clear history (load path).
  - `undo(&self) -> bool`
  - `redo(&self) -> bool`
  - `is_dirty(&self) -> bool` — current points differ from the saved baseline.
  - `mark_saved(&self)` — snapshot current points as baseline.
  - `can_undo(&self) -> bool`
  - `can_redo(&self) -> bool`
- **Implemented by**: `DrawingController`.
- **Called by**: canvas (add/read), app (undo/redo/dirty/save/load), palette-independent logic.

### Driven port: `WindowActions`
- **Methods**: `minimize(&self)`, `close(&self)`.
- **Implemented by**: `WindowActionAdapter` (queues `WindowCommand` over an mpsc channel).
- **Consumed by**: `WindowActionBridge::apply_to(&egui::Context)` once per frame, which emits `ViewportCommand::Minimized(true)` / `ViewportCommand::Close`.

### Use case: `SaveUseCase` (defined in `application/save.rs`)
- **Methods**:
  - `save(&self, drawing: &dyn DrawingUseCase, camera: &Camera) -> Result<(), SaveError>` — requires a current path.
  - `save_as(&self, path: PathBuf, drawing: &dyn DrawingUseCase, camera: &Camera) -> Result<(), SaveError>`.
  - `current_path(&self) -> Option<PathBuf>`.
- **Errors** (`SaveError`): `NoPath`, `Serialize(serde_json::Error)`, `Io(std::io::Error)`.
- **Implemented by**: `SaveController<FS: FileSystem>`.

### Use case: `LoadUseCase` (defined in `application/load.rs`)
- **Methods**:
  - `load(&self, path: PathBuf) -> Result<LoadResult, LoadError>`.
  - `open(&self) -> Result<Option<LoadResult>, LoadError>` — currently a stub returning `Ok(None)`; the UI owns dialog selection.
- **Errors** (`LoadError`): `Io`, `Deserialize`, `UnsupportedVersion(u32)`, `LegacyEncryptedFormat`.
- **Implemented by**: `LoadController<FS: FileSystem>`.

### Abstraction: `FileSystem` (two separate traits)
- `application/load.rs`: `fn read(&self, path: &Path) -> std::io::Result<String>`.
- `application/save.rs`: `fn write(&self, path: &Path, content: &str) -> std::io::Result<()>`.
- **Implementations**: `StdFileSystem` (both), plus in-test `MemFS` / `FailingFS`.

### Abstraction: `FileDialog` (`adapters/ui/file_dialog.rs`)
- **Methods**:
  - `save_dialog(&self, default_name: &str) -> Option<PathBuf>`
  - `save_new_dialog(&self, default_name: &str) -> Option<PathBuf>` — guarantees a non-existing path.
  - `open_dialog(&self) -> Option<PathBuf>`
- **Implementations**: zenity-backed production adapter, `MockFileDialog` for tests.

### Abstraction: `Command` (`core/command.rs`)
- **Methods**: `execute(&mut self, document: &mut Document)`, `undo(&mut self, document: &mut Document)`.
- **Implementations**: `AddPointCommand`.

### Presentation API (pure functions)

| Function | Input | Output |
|---|---|---|
| `click_action(tool, point)` | `Option<Tool>`, `Point` | `Option<CanvasAction>`; only `Some(Tool::Point)` yields `AddPoint`. |
| `find_snap_target(drawing, camera, x, y, radius)` | drawing, camera, screen coords, radius px | `Option<SnapTarget>` (closest point within radius). |
| `palette::components(selected)` | `Option<Tool>` | iterator of `Component` (separator + 5 icon buttons). |
| `main_bar::view_model(document_title, dirty)` | optional name, dirty flag | `MainBarModel` (app title, document title with `*`, menus). |
| `new_project::dialog_model()` | — | `DialogModel<NewProjectChoice>` (Save / Don't Save). |
| `open_project::dialog_model()` | — | `DialogModel<OpenProjectChoice>` (Save / Don't Save / Cancel). |

## Data Models

### `Point` (`core/document.rs`)
- **Fields**: `x: f64`, `y: f64` (world coordinates, Y-up).
- **Relationships**: stored in `Document`; converted to `PointData`.
- **Validation**: none; any finite or non-finite `f64` is accepted.

### `Document` (`core/document.rs`)
- **Fields**: `points: Vec<Point>` (private, insertion order).
- **Relationships**: serialized as `DocumentData`.
- **Validation**: index-based insert/remove guard bounds.

### `Camera` (`presentation/canvas.rs`)
- **Fields**: `origin: Point`, `zoom: f32`.
- **Relationships**: maps world ↔ screen; serialized as `CameraData`.
- **Validation**: zoom clamped to `0.01..=10_000`; non-finite or non-positive zoom factors ignored; loaded zoom clamped.

### `Tool` (`core/model.rs`)
- **Variants**: `Point`, `Line`, `Circle`, `Rectangle`, `Arc`.
- **Relationships**: drives palette selection and `click_action`.
- **Validation**: at most one selected; `None` means no tool.

### `SamcadFile` (`core/format.rs`)
- **Fields**: `samcad_version: u32`, `saved_at: String` (RFC 3339), `machine: MachineInfo`, `document: DocumentData`, `camera: CameraData`.
- **Relationships**: top-level JSON object.
- **Validation**: `samcad_version` must equal `SamcadFile::CURRENT_VERSION` (1); legacy base64-looking content is rejected with a dedicated error.

### `DocumentData` (`core/format.rs`)
- **Fields**: `version: u32` (currently 1), `points: Vec<PointData>`.
- **Relationships**: nested in `SamcadFile`.
- **Validation**: `version` is written but not range-checked on load.

### `PointData` (`core/format.rs`)
- **Fields**: `x: f64`, `y: f64`.
- **Serialization**: `{"x":1.5,"y":-2.5}`.

### `CameraData` (`core/format.rs`)
- **Fields**: `origin_x: f64`, `origin_y: f64`, `zoom: f32`.

### `MachineInfo` (`core/format.rs`)
- **Fields**: `hostname: String`, `ip: String`.
- **Validation**: fallbacks are `"unknown"`; save never blocks on detection failure.

### `GraphicsConfig` (`adapters/config/mod.rs`)
- **Fields**: `snap_indicator_color`, `selection_color`, `point_color` (`egui::Color32`), `point_radius: f32`.
- **Validation**: malformed `config/samcad.env` values fall back to defaults.

### Error types

| Type | Variants | Produced by |
|---|---|---|
| `SaveError` | `NoPath`, `Serialize`, `Io` | `SaveController` |
| `LoadError` | `Io`, `Deserialize`, `UnsupportedVersion`, `LegacyEncryptedFormat` | `LoadController` |
