# Components — Line Creation

**Stage**: Application Design
**Scope**: Components touched or introduced by the line-creation feature. Existing hexagonal layering is preserved; no new crate or module root is added.

---

## Layer Overview

| Layer | Module | Role in this feature |
|---|---|---|
| `core` | `document` | Identity, `Point`, `Line`, document mutation and resolution |
| `core` | `format` | Document schema v2, validation, v1 migration input |
| `core` | `command` | `AddPointCommand` update, new `AddLineCommand` |
| `core` | `ports` | `DrawingUseCase` additions |
| `presentation` | `canvas` | `LineDraft`, extended `CanvasAction`, click semantics, snapping targets |
| `application` | `drawing` | Draft-independent use cases, full-document dirty baseline |
| `application` | `load` | Version-aware load and validation gate |
| `application` | `save` | Version 2 serialization (unchanged flow) |
| `adapters` | `ui/canvas` | Painting, culling, rubber band |
| `adapters` | `ui/app` | Input wiring, `Esc`, draft lifecycle |
| `adapters` | `config` | Line colour/width settings |
| `tests` | `ui_kittest` | End-to-end journeys |

---

## Core Components

### C1 — `core::document::Point` (entity, modified)

**Purpose**: A drawing point with a permanent document-scoped identity and a coordinate.

**Responsibilities**
- Carry `PointId` and `Coords`.
- Compare by identity and coordinates (derived equality).

**Interface**
- Fields `id: PointId`, `coords: Coords`.
- Coordinate comparison helpers are inherited from `Coords`.

**Responsibility boundary**: Knows nothing about lines, rendering or serialization shape.

---

### C2 — `core::document::Coords` (value object, introduced)

**Purpose**: A coordinate pair in world units, separated from identity.

**Responsibilities**
- Replace the coordinate-only meaning previously carried by `Point`.
- Remain `Copy`, comparable and finite-checkable.

**Rationale**: Identity belongs to geometry records, not to camera math or click positions. Separating `Coords` keeps `Camera`, `SnapTarget` and `CanvasAction` free of meaningless identifiers.

---

### C3 — `core::document::Line` (entity, introduced)

**Purpose**: A straight segment between two identified points, with cached coordinates as a fallback.

**Responsibilities**
- Store `LineId`, two `LineEndpoint`s (point identifier plus cached coordinates).
- Preserve insertion order in the document.

**Responsibility boundary**: Does not resolve itself; resolution requires the owning `Document`, because only it knows which points still exist.

---

### C4 — `core::document::Document` (aggregate, modified)

**Purpose**: The drawing being edited. Becomes the single source of truth for points, lines and identifier allocation.

**Responsibilities**
- Allocate monotonic `PointId` and `LineId` values; never reuse an identifier.
- Add, insert and remove points and lines while keeping identifier allocation intact.
- Resolve a line's endpoint coordinates: live point when present, cached coordinates otherwise.
- Convert to and from `DocumentData`, including version handling.
- Expose counters so serialization can persist them.

**Interface**: see `component-methods.md`.

**Responsibility boundary**: No UI types, no configuration, no file I/O.

---

### C5 — `core::format::DocumentData` (schema, modified)

**Purpose**: Serializable shape of the document at version 2, with strict validation.

**Responsibilities**
- Describe points with identifiers, lines with endpoint references and cached coordinates, and both identifier counters.
- Validate structural integrity and coordinate finiteness.
- Define the current document schema version (`2`).

**Responsibility boundary**: No knowledge of how a document is edited; a pure data contract with validation.

---

### C6 — `core::command::AddLineCommand` (command, introduced)

**Purpose**: Make line creation undoable and redoable as one step.

**Responsibilities**
- On first execute, add the line and remember its identifier, index and content.
- On undo, remove exactly that line.
- On redo, reinsert the same line at the same index with the same identifier.

**Responsibility boundary**: Does not create endpoint points; those are separate `AddPointCommand`s, which is what produces the approved three-step undo.

---

### C7 — `core::ports::DrawingUseCase` (port, extended)

**Purpose**: The driving port the UI uses to mutate and read the drawing.

**New responsibilities**
- `add_line(start, end) -> Option<LineId>`
- `line_position(id)`, `for_each_line(visit)`
- Point coordinates lookup by identifier for snapping and preview
- Dirty-state comparisons against a full-document baseline

---

## Presentation Components

### C8 — `presentation::canvas::LineDraft` (state value, introduced)

**Purpose**: Remember the pending first endpoint between two clicks.

**Responsibilities**
- Hold `Option<PointId>`.
- Clear on commit or cancel.
- On commit, be immediately re-seeded with the committed end point so chaining works.

**Responsibility boundary**: Contains no egui types and performs no drawing. Owned by `SamcadApp`, so it survives frames but not documents.

---

### C9 — `presentation::canvas::click_action` (function, modified)

**Purpose**: Translate a click into an intent, given the active tool, the draft state, the optional snap target and the world position.

**Responsibilities**
- Point tool: produce an add-point action.
- Line tool, idle: produce a begin-line action, either with a snapped identifier or with coordinates to create.
- Line tool, pending: produce a complete-line action, rejecting a target equal to the pending start.
- Return `None` for a same-point second click so no zero-length line can be created.

---

### C10 — `presentation::canvas::SnapTarget` (value, modified)

**Purpose**: Identify what the cursor is snapping to.

**Responsibilities**: Carry both `PointId` and `Coords`, so callers can either reference the point or draw the indicator.

---

## Application Components

### C11 — `application::drawing::DrawingController` (service, modified)

**Purpose**: Own the document, command history and saved baseline.

**New responsibilities**
- Implement `add_line`, line iteration and point lookup.
- Keep the saved baseline as a full `Document` snapshot (points, identities, lines) rather than a point vector.
- Allocate identifiers only through `Document`, never in the adapter.

**Responsibility boundary**: Holds no line-draft state; that belongs to the UI gesture, per the approved answer.

---

### C12 — `application::load::LoadController` (service, modified)

**Purpose**: Turn a `.samcad` file into a document and camera.

**New responsibilities**
- Accept document versions 1 and 2, reject anything newer.
- Validate before constructing the document, returning typed errors.
- Migrate version 1 documents by assigning sequential identifiers and an empty line collection.

---

### C13 — `application::save::SaveController` (service, modified)

**Purpose**: Serialize the current document and camera.

**New responsibilities**: Emit `DocumentData` version 2 with counters, identified points and lines. Composition and file writing are unchanged.

---

## Adapter Components

### C14 — `adapters::ui::canvas` (rendering, modified)

**Purpose**: Paint points, committed lines and the rubber-band preview inside the visible rectangle.

**Responsibilities**
- Paint committed lines with `GraphicsConfig::line_color` and `line_width`, culled by the same visible-rectangle test as points.
- Paint the preview after committed geometry, from the pending start point to the cursor.
- Keep painting free of document mutation.

---

### C15 — `adapters::ui::app::SamcadApp` (controller, modified)

**Purpose**: Wire input, draft state and use cases together.

**Responsibilities**
- Own `LineDraft`.
- Resolve click actions into `DrawingController` calls.
- Clear the draft on tool switch and on `Esc`.
- Re-seed the draft after a commit to support chaining.
- Mark the drawing dirty through the controller, not by touching the document.

---

### C16 — `adapters::config::GraphicsConfig` (configuration, modified)

**Purpose**: Hold stroke settings for committed lines.

**Responsibilities**: `line_color` (default white) and `line_width` (default `1.0`), parsed from `LINE_COLOR` and `LINE_WIDTH` in `config/samcad.env`, falling back to defaults.

---

## Test Components

### C17 — `tests/ui_kittest` (test harness, extended)

**Purpose**: Exercise the real widget tree for the approved journeys.

**Responsibilities**: Select the tool, click canvas positions at known zoom, assert committed lines, preview state, chaining, cancellation and legacy-file open.

### C18 — `proptest` suite (new test module)

**Purpose**: Generate documents and command sequences to verify round-trip, invariants and undo/redo consistency. Lives beside existing unit tests; no runtime dependency.

---

## Component Summary Table

| ID | Component | Type | Change |
|---|---|---|---|
| C1 | `Point` | Entity | Modified |
| C2 | `Coords` | Value object | Introduced |
| C3 | `Line` | Entity | Introduced |
| C4 | `Document` | Aggregate | Modified |
| C5 | `DocumentData` | Schema | Modified (v2) |
| C6 | `AddLineCommand` | Command | Introduced |
| C7 | `DrawingUseCase` | Port | Extended |
| C8 | `LineDraft` | State value | Introduced |
| C9 | `click_action` | Pure function | Modified |
| C10 | `SnapTarget` | Value | Modified |
| C11 | `DrawingController` | Service | Modified |
| C12 | `LoadController` | Service | Modified |
| C13 | `SaveController` | Service | Modified |
| C14 | `adapters::ui::canvas` | Renderer | Modified |
| C15 | `SamcadApp` | Controller | Modified |
| C16 | `GraphicsConfig` | Configuration | Modified |
| C17 | `ui_kittest` | Test harness | Extended |
| C18 | `proptest` suite | Test suite | Introduced |
