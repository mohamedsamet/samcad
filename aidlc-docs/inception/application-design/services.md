# Services — Line Creation

**Stage**: Application Design
**Scope**: Orchestration of the feature across existing layers. No new service objects are introduced; the existing controllers and pure functions gain responsibilities.

---

## Service Inventory

| ID | Service | Layer | Role |
|---|---|---|---|
| S1 | Line interaction service | adapter + presentation + application | Turn pointer clicks into document mutations and draft transitions |
| S2 | Command orchestration service | application (`DrawingController`) | Execute and reverse line/point mutations through history |
| S3 | Persistence service | application (`SaveController`, `LoadController`) + `core::format` | Save version 2, load versions 1 and 2, validate |
| S4 | Rendering service | adapter (`ui::canvas`) + presentation (`Camera`) | Paint committed geometry and the rubber band with culling |
| S5 | Snap resolution service | presentation (`find_snap_target`) | Find the nearest point within the radius and expose its identity |

---

## S1 — Line Interaction Service

### Responsibility

Own the gesture: from pointer position to a committed line, including chaining and cancellation, without letting UI code mutate the document directly.

### Participants

- `SamcadApp` (caller, owner of `LineDraft`)
- `find_snap_target` (pure)
- `click_action` (pure)
- `DrawingUseCase` (`add_point`, `add_line`, `point_coords`)

### Flow — first endpoint

1. Adapter converts the pointer to canvas-local screen coordinates and calls `find_snap_target`, producing `Option<SnapTarget>`.
2. Adapter converts the cursor to `Coords` with `Camera::screen_to_world` (raw position, not snapped).
3. `click_action(tool, draft, snapped_id, world)` returns an intent.
4. For `BeginLine { start }`: `draft.begin(start)`.
5. For `CreateAndBeginLine(coords)`: `drawing.add_point(coords)` → `PointId` → `draft.begin(id)`.
6. No document line exists yet; no undo entry is created by steps 4-5 beyond the possible point creation.

### Flow — second endpoint

1. Same snap resolution.
2. `click_action` inspects `draft.start()`.
3. On `CompleteLine { start, end }`: `drawing.add_line(start, end)`.
4. On `CreateAndCompleteLine { start, coords }`: `drawing.add_point(coords)` → end → `drawing.add_line(start, end)`.
5. After a successful add, `draft.complete_with(end)` clears the previous start and re-seeds the draft with `end`.
6. On success the committed line is one undo entry; any point created in the same gesture is its own earlier entry.

### Flow — cancellation

| Trigger | Effect |
|---|---|
| `Esc` | `draft.clear()`; no document change; if a point was already created for the pending start, it remains and stays undoable |
| Tool switch | `resync_draft_for_tool()` clears the draft |
| Same-point second click | `click_action` returns `None`; draft unchanged |

### Draft state machine

```text
Idle --first click (snapped or created)--> Pending(start)
Pending --second click at a different target--> commit --> Pending(new end)   (chaining)
Pending --second click at the same point--> Pending(start)                    (rejected)
Pending --Esc--> Idle
Pending --tool switch--> Idle
Idle --Esc--> Idle
```

### Boundary rules

- The adapter never constructs `Point` or `Line` values and never touches `Document`.
- `click_action` never allocates identifiers and never mutates the drawing.
- `DrawingController` never reads UI state such as the draft or the camera.

---

## S2 — Command Orchestration Service

### Responsibility

Keep every document mutation reversible and keep the dirty flag honest.

### Flow — add point

1. `DrawingController::add_point(coords)` borrows the document and history.
2. Executes `AddPointCommand`, which allocates identity inside `Document`.
3. Command history records the point and index.

### Flow — add line

1. `DrawingController::add_line(start, end)` borrows the document and history.
2. Executes `AddLineCommand`.
3. `Document::add_line` rejects a missing or identical endpoint pair and returns `None`; the controller propagates `None` without pushing a command.

### Flow — undo/redo

1. History pops or pushes commands as today.
2. `AddLineCommand` removes or reinserts exactly one line.
3. `AddPointCommand` removes by identifier or reinserts the same `Point` (identifier preserved).
4. Identifier counters are never rewound, so redo cannot collide and future additions cannot reuse an undone identifier for different geometry.

### Flow — dirty state

1. `mark_saved` snapshots the whole `Document`.
2. `is_dirty` compares the live document to that snapshot, including point identifiers and lines.
3. `replace_document` resets the baseline to the loaded document and clears history.

---

## S3 — Persistence Service

### Save flow

1. `SamcadApp` resolves the target path (existing dialog logic).
2. `SaveController::save_as` reads points and lines through the drawing port.
3. `Document::to_data` emits `DocumentData` version 2 with `next_point_id`, `next_line_id`, points and lines.
4. Envelope `SamcadFile` keeps `samcad_version = 1`, so older readers still parse the envelope and then fail on the document version rather than on the file version.
5. JSON is written through the existing adapter; `mark_saved` follows on success only.

### Load flow

1. Read the file; reject the legacy encrypted blob as today.
2. Parse the envelope; reject an unsupported envelope version as today.
3. Inspect `document.version`:
   - `1` → `migrate_v1()` (sequential identifiers, empty lines, counters initialised), then `validate()`.
   - `2` → `validate()` directly.
   - anything else → `DocumentDataError::UnsupportedVersion`.
4. `Document::from_data` builds the document.
5. Camera is restored from the envelope.
6. On any error the current document, camera and history are left untouched.

### Validation gates

| Gate | Rejects |
|---|---|
| Finite coordinates | `NaN`, `±inf` in points or cached endpoint coordinates |
| Distinct endpoints | A line whose start and end reference the same point |
| Reference integrity | A line whose endpoint has neither a live point nor cached coordinates |
| Unique identifiers | Duplicate point or line identifiers |
| Counter consistency | `next_point_id`/`next_line_id` not greater than the maximum identifier present |

### Error contract

- Errors surface as `LoadError::InvalidDocument(DocumentDataError)`.
- Messages remain generic user-facing strings; internal identifiers are not rendered in the UI.
- No `unwrap`/`expect` on file-derived data.

---

## S4 — Rendering Service

### Responsibility

Paint committed lines and the rubber band efficiently and consistently with point rendering.

### Flow — committed lines

1. Determine the visible world rectangle from `Camera` and the canvas `Rect`.
2. For each line obtained from `for_each_line`, compute both endpoint coordinates with `resolve_line`.
3. Skip the segment when its bounding box misses the visible rectangle (culling; same policy as points).
4. Paint with `Stroke::new(graphics.line_width, graphics.line_color)` via `Camera::world_to_screen`.

### Flow — preview

1. If `draft.is_pending()`, obtain the start coordinates with `point_coords`.
2. Draw a segment from the start to the current pointer screen position.
3. Paint the preview after committed geometry, in the same layer, using the same stroke configuration.
4. Paint the existing snap indicator when a target is active.

### Boundary rules

- Painting is read-only.
- No allocation of document structures per frame.
- Preview never appears in saved files or in undo history.

---

## S5 — Snap Resolution Service

### Responsibility

Provide one snap rule for points and lines, unchanged from the current editor.

### Contract

1. Iterate existing points through the drawing port.
2. Convert each to screen coordinates with the camera.
3. Keep the nearest point whose screen distance is within `SNAP_RADIUS_PX` (10 px).
4. Return `SnapTarget::Point { id, coords }`.
5. Callers decide whether the snap means "create point here" (no target) or "use this point" (target present).

Reusing this service is what satisfies the requirement that line endpoints snap using the existing sticky behaviour.

---

## Cross-Service Error Handling

| Situation | Service behaviour |
|---|---|
| Click outside snap radius | S1 creates a point (approved rule Q3 = C) |
| Second click on the same point | S1 produces no action; draft unchanged; no error surfaced |
| `add_line` fails because a point vanished | S2 returns `None`; adapter leaves the draft pending and surfaces no crash |
| Invalid file | S3 returns a typed error; UI shows a generic message; current drawing intact |
| Missing cached coordinates | S3 rejects at validation, so S4 never paints an unresolvable line |

---

## Security and Resiliency Notes (applicable rules)

- **SECURITY-13 / SECURITY-15**: all file-derived input passes typed deserialization plus validation; no `unsafe`; failures are typed and fail closed.
- **SECURITY-10**: dependency scan requirement carried into Build and Test; `proptest` is dev-only.
- **RESILIENCY-10**: the only external calls are local file reads/writes through the `FileSystem` port, which return `Result`; no unbounded waits.
- All other SECURITY and RESILIENCY rules remain N/A for a local, offline binary, as recorded in the requirements compliance table.

---

## Property-Based Test Hooks (PBT-01 input for Functional Design)

| Service area | Candidate properties |
|---|---|
| S2 command orchestration | Stateful sequences of add-point/add-line/undo/redo match a reference model (PBT-06) |
| S3 persistence | `from_data(to_data(document)) == document` (PBT-02); counters and ordering preserved (PBT-03) |
| S1 resolution | Every line in a valid document resolves to two finite coordinates (PBT-03) |

These are confirmed and expanded during Functional Design, which owns the "Testable Properties" section.
