# Component Methods — Line Creation

**Stage**: Application Design
**Note**: Signatures and contracts only. Business-rule detail is defined per unit in Functional Design.

Rust notation is used because the implementation language is fixed. Types are shown with their defining module the first time they appear.

---

## `core::document`

### `struct Coords`

```rust
pub struct Coords { pub x: f64, pub y: f64 }

impl Coords {
    pub fn is_finite(&self) -> bool;
    pub fn distance_to(&self, other: &Coords) -> f64;
}
```

| Method | Purpose | Input | Output |
|---|---|---|---|
| `is_finite` | Reject `NaN`/`inf` before persistence or validation | — | `true` when both values are finite |
| `distance_to` | Distance in world units | Other coordinates | `f64` |

`Coords` replaces the coordinate-only use of the old `Point` type in camera math, snapping and click actions.

---

### `struct PointId` / `struct LineId`

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PointId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LineId(pub u64);
```

Newtype wrappers prevent mixing the two identifier kinds at call sites.

---

### `struct Point`

```rust
pub struct Point {
    pub id: PointId,
    pub coords: Coords,
}
```

Derives `Clone, Copy, Debug, PartialEq`.

---

### `struct LineEndpoint`

```rust
pub struct LineEndpoint {
    pub point: PointId,
    pub cached: Coords,
}
```

`cached` holds the coordinates at creation time and is the fallback when the referenced point no longer exists.

---

### `struct Line`

```rust
pub struct Line {
    pub id: LineId,
    pub start: LineEndpoint,
    pub end: LineEndpoint,
}
```

Derives `Clone, Copy, Debug, PartialEq`.

---

### `struct Document`

```rust
impl Document {
    // Points
    pub fn add_point(&mut self, coords: Coords) -> PointId;
    pub fn insert_point(&mut self, index: usize, point: Point);
    pub fn remove_point(&mut self, id: PointId) -> Option<(usize, Point)>;
    pub fn points(&self) -> &[Point];
    pub fn point(&self, id: PointId) -> Option<&Point>;
    pub fn point_index(&self, id: PointId) -> Option<usize>;

    // Lines
    pub fn add_line(&mut self, start: PointId, end: PointId) -> Option<LineId>;
    pub fn insert_line(&mut self, index: usize, line: Line);
    pub fn remove_line(&mut self, id: LineId) -> Option<(usize, Line)>;
    pub fn lines(&self) -> &[Line];
    pub fn line(&self, id: LineId) -> Option<&Line>;
    pub fn line_index(&self, id: LineId) -> Option<usize>;
    pub fn resolve_endpoints(&self, line: &Line) -> (Coords, Coords);

    // Identity allocation
    pub fn next_point_id(&self) -> u64;
    pub fn next_line_id(&self) -> u64;

    // Persistence
    pub fn to_data(&self) -> DocumentData;
    pub fn from_data(data: DocumentData) -> Self;
}
```

| Method | Purpose | Notes |
|---|---|---|
| `add_point` | Append a point and allocate its identifier | Counter increments; never decremented |
| `insert_point` | Restore a point at a known index (redo) | Preserves the supplied identifier and raises the counter past it if needed |
| `remove_point` | Remove by identifier | Returns the removed index and point for undo |
| `point_index` | Locate a point for command bookkeeping | `None` if absent |
| `add_line` | Create a line between two existing, distinct points | Returns `None` when either point is missing or the identifiers are equal |
| `insert_line` | Restore a line at a known index (redo) | Preserves identifier and cached coordinates |
| `remove_line` | Remove by identifier | Returns the removed index and line for undo |
| `resolve_endpoints` | Coordinates to paint | Live point coordinates when the point exists, cached coordinates otherwise |
| `next_point_id` / `next_line_id` | Persist counters | Read by `to_data` |
| `to_data` | Build version 2 serializable data | Includes counters, points, lines |
| `from_data` | Rebuild a document from validated data | Version 1 input is normalised by the loader before this call |

---

## `core::format`

### `struct DocumentData`

```rust
pub struct DocumentData {
    pub version: u32,
    pub next_point_id: u64,
    pub next_line_id: u64,
    pub points: Vec<PointData>,
    pub lines: Vec<LineData>,
}

pub struct PointData { pub id: u64, pub x: f64, pub y: f64 }

pub struct LineData {
    pub id: u64,
    pub start_point_id: u64,
    pub end_point_id: u64,
    pub start_cached_x: f64,
    pub start_cached_y: f64,
    pub end_cached_x: f64,
    pub end_cached_y: f64,
}
```

Deserialization uses `#[serde(deny_unknown_fields)]` on all three structs.

```rust
impl DocumentData {
    pub const CURRENT_VERSION: u32 = 2;

    pub fn validate(&self) -> Result<(), DocumentDataError>;
    pub fn migrate_v1(&mut self) -> Result<(), DocumentDataError>;
}

pub enum DocumentDataError {
    UnsupportedVersion(u32),
    NonFiniteCoordinate { entity: &'static str },
    ZeroLengthLine { line_id: u64 },
    DanglingEndpoint { line_id: u64, point_id: u64 },
    DuplicateId { entity: &'static str, id: u64 },
    CounterBelowMaximum { counter: &'static str, value: u64 },
}
```

| Method | Purpose | Notes |
|---|---|---|
| `validate` | Structural and numeric integrity | Once a single validation pass is needed by both v1 and v2 |
| `migrate_v1` | Convert a version 1 payload in place | Assigns `0..n` point identifiers, sets `next_point_id = n`, `next_line_id = 0`, `lines` empty, sets `version = 2` |

---

## `core::command`

```rust
pub struct AddPointCommand {
    coords: Coords,
    allocated: Option<Point>,
    index: usize,
}

impl AddPointCommand {
    pub fn new(coords: Coords) -> Self;
}

pub struct AddLineCommand {
    start: PointId,
    end: PointId,
    restored: Option<(usize, Line)>,
}

impl AddLineCommand {
    pub fn new(start: PointId, end: PointId) -> Self;
}
```

Both implement the existing `Command` trait:

```rust
pub trait Command {
    fn execute(&mut self, document: &mut Document);
    fn undo(&mut self, document: &mut Document);
}
```

| Command | First execute | Undo | Redo |
|---|---|---|---|
| `AddPointCommand` | Allocates an identifier and remembers the full point and index | Removes by identifier; counter stays advanced | Reinserts the same point at the same index |
| `AddLineCommand` | Creates the line and remembers identifier, index and cached coordinates | Removes by identifier | Reinserts the same line at the same index |

---

## `core::ports`

```rust
pub trait DrawingUseCase {
    fn add_point(&self, coords: Coords) -> PointId;
    fn add_line(&self, start: PointId, end: PointId) -> Option<LineId>;

    fn for_each_point(&self, visit: &mut dyn FnMut(&Point));
    fn for_each_line(&self, visit: &mut dyn FnMut(&Line));

    fn point_coords(&self, id: PointId) -> Option<Coords>;
    fn resolve_line(&self, line: &Line) -> (Coords, Coords);

    fn undo(&self) -> bool;
    fn redo(&self) -> bool;
    fn is_dirty(&self) -> bool;
    fn mark_saved(&self);
    fn can_undo(&self) -> bool;
    fn can_redo(&self) -> bool;

    fn replace_document(&self, document: Document);
    fn clear(&self);
}
```

`add_point` now allocates identity, so the port no longer accepts a pre-built entity. Call sites that only need coordinates pass `Coords`.

---

## `presentation::canvas`

```rust
pub struct LineDraft { start: Option<PointId> }

impl LineDraft {
    pub fn new() -> Self;
    pub fn start(&self) -> Option<PointId>;
    pub fn is_pending(&self) -> bool;
    pub fn begin(&mut self, start: PointId);
    pub fn clear(&mut self);
    pub fn complete_with(&mut self, end: PointId) -> PointId;
}

pub enum CanvasAction {
    AddPoint(Coords),
    BeginLine { start: PointId },
    CreateAndBeginLine(Coords),
    CompleteLine { start: PointId, end: PointId },
    CreateAndCompleteLine { start: PointId, coords: Coords },
}

pub fn click_action(
    tool: Option<Tool>,
    draft: &LineDraft,
    snapped: Option<PointId>,
    world: Coords,
) -> Option<CanvasAction>;
```

| Case | Inputs | Result |
|---|---|---|
| Point tool, any | `tool = Point` | `AddPoint(world)` |
| Line tool, no pending start, snapped | `draft.start() = None`, `snapped = Some(id)` | `BeginLine { start: id }` |
| Line tool, no pending start, unsnapped | `draft.start() = None`, `snapped = None` | `CreateAndBeginLine(world)` |
| Line tool, pending, snapped to a different point | `draft.start() = Some(a)`, `snapped = Some(b)`, `a != b` | `CompleteLine { start: a, end: b }` |
| Line tool, pending, unsnapped | `draft.start() = Some(a)`, `snapped = None` | `CreateAndCompleteLine { start: a, coords: world }` |
| Line tool, pending, snapped to the same point | `a == b` | `None` (zero-length rejected) |
| Other tools | — | `None` |

`complete_with` clears the previous start and returns the end identifier, which the caller uses to re-seed the draft for chaining.

```rust
pub enum SnapTarget {
    Point { id: PointId, coords: Coords },
}

impl SnapTarget {
    pub fn id(&self) -> PointId;
    pub fn coords(&self) -> Coords;
}

pub fn find_snap_target(
    drawing: &dyn DrawingUseCase,
    camera: &Camera,
    cursor_screen_x: f32,
    cursor_screen_y: f32,
    snap_radius_px: f32,
) -> Option<SnapTarget>;
```

`Camera::screen_to_world` and `world_to_screen` now speak `Coords`.

---

## `adapters::config`

```rust
pub struct GraphicsConfig {
    pub snap_indicator_color: egui::Color32,
    pub selection_color: egui::Color32,
    pub point_color: egui::Color32,
    pub point_radius: f32,
    pub line_color: egui::Color32,   // new, default WHITE
    pub line_width: f32,             // new, default 1.0
}
```

| Env key | Field | Default |
|---|---|---|
| `LINE_COLOR` | `line_color` | white |
| `LINE_WIDTH` | `line_width` | `1.0` |

Parsing reuses `parse_env_file`/`parse_rgba` and falls back to defaults on missing or malformed values.

---

## `adapters::ui::canvas`

```rust
pub fn show(
    ui: &mut egui::Ui,
    drawing: &dyn DrawingUseCase,
    camera: &Camera,
    graphics: &GraphicsConfig,
    draft: &LineDraft,
    response: &egui::Response,
);
```

Internal helpers:

```rust
fn paint_line(painter: &egui::Painter, camera: &Camera, graphics: &GraphicsConfig, a: Coords, b: Coords);
fn paint_preview_line(painter: &egui::Painter, camera: &Camera, graphics: &GraphicsConfig, start: Coords, cursor_screen: egui::Pos2);
fn is_visible(a: Coords, b: Coords, visible: egui::Rect, camera: &Camera) -> bool;
```

| Helper | Purpose |
|---|---|
| `paint_line` | Draw a committed stroke with configured colour/width |
| `paint_preview_line` | Draw the rubber band from the pending start to the pointer |
| `is_visible` | Cull a segment whose bounding box misses the visible rectangle |

---

## `adapters::ui::app`

```rust
impl SamcadApp {
    fn handle_canvas_action(&mut self, action: CanvasAction);
    fn cancel_line_draft(&mut self);
    fn resync_draft_for_tool(&mut self);
}
```

| Method | Purpose |
|---|---|
| `handle_canvas_action` | Execute the intent: create points if required, call `add_line`, then update the draft |
| `cancel_line_draft` | Clear the draft on `Esc` without touching the document |
| `resync_draft_for_tool` | Clear the draft when the active tool changes |

---

## `application::drawing`

```rust
pub struct DrawingController {
    document: RefCell<Document>,
    history: RefCell<CommandHistory>,
    saved_document: RefCell<Document>,
}
```

Method contracts are those of the extended `DrawingUseCase`; the struct no longer stores `saved_points`.

---

## `application::load`

```rust
pub fn load(&self, path: PathBuf) -> Result<LoadResult, LoadError>;
```

Additional error variants:

```rust
#[error("invalid document: {0}")]
InvalidDocument(#[from] DocumentDataError),
```

Load order: read → legacy-blob check → envelope version check → `document.validate()` or `document.migrate_v1()` then `validate()` → `Document::from_data`.

---

## Test Contracts

| Suite | Contract under test |
|---|---|
| `ui_kittest` | Tool selection, two-click commit, preview presence, chaining, `Esc`, same-point rejection, legacy open |
| Unit tests | Document identity, line add/remove/insert, resolution fallback, command undo/redo, `DocumentData` validation, migration |
| `proptest` | `to_data`/`from_data` round-trip, invariants, stateful command sequences |
