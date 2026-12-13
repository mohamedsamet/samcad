# User Stories — Line Creation Between Two Points

**Requirement source**: `docs/line-creation/requirements.md`
**Requirements baseline**: `aidlc-docs/inception/requirements/requirements.md`
**Persona**: Amine — the precision drafter (`personas.md`)
**Generated**: 2026-12-13T17:59:12Z
**Format decisions** (from `plans/story-generation-plan.md`): user-journey breakdown, coarse granularity, Given/When/Then acceptance criteria, no prioritisation, edge cases as scenarios inside their story, enabler work as tagged stories.

---

## Story Map

| ID | Story | Type | Covers |
|---|---|---|---|
| LS-001 | Create a line between two points | Journey | FR-1, FR-2, FR-3, FR-4, FR-10, NFR-1, NFR-2 |
| LS-002 | Chain and cancel line creation | Journey | FR-5, NFR-2 |
| LS-003 | Undo and redo a line | Journey | FR-9, FR-11, NFR-6 |
| LS-004 | Save and reopen drawings that contain lines | Journey | FR-8, FR-11, NFR-3, NFR-7 |
| EN-001 | Stable point identity | Enabler | FR-6, DM-1, DM-2, NFR-4 |
| EN-002 | `.samcad` document migration from version 1 to 2 | Enabler | FR-8, DM-3, DM-4, NFR-3, NFR-7 |
| EN-003 | Property-based test generators and properties | Enabler | NFR-6, PBT-02/03/06/07/08/09/10 |

---

# Journey Stories

## LS-001 — Create a line between two points

**As** Amine, the precision drafter,
**I want** to click two points and get a line between them, with the click snapping to an existing point whenever I aim near one,
**so that** I can connect existing geometry exactly where I intend without creating duplicate points.

**Context**: The Line tool exists in the toolbar but currently does nothing. Selecting it arms creation; a first click sets the start, a second click sets the end and commits the line. A rubber band follows the cursor between the two clicks.

**Acceptance Criteria**

### AC-1 — The Line tool arms creation
- **Given** no line is in progress
- **When** Amine selects the Line tool in the toolbar
- **Then** the tool shows as active, the cursor is ready to place an endpoint, and no geometry has changed

### AC-2 — A click near an existing point snaps to it
- **Given** the Line tool is active and an existing point is within 10 screen pixels of the pointer
- **When** Amine performs the first click
- **Then** that existing point becomes the start endpoint, the snap indicator is shown for it, and no new point marker is added

### AC-3 — A click away from every point creates the endpoint
- **Given** the Line tool is active and no existing point is within 10 screen pixels of the pointer
- **When** Amine performs the first click
- **Then** a new point marker appears exactly at the clicked world position and becomes the start endpoint

### AC-4 — The second endpoint follows the same rule
- **Given** a start endpoint is selected
- **When** Amine clicks within 10 screen pixels of an existing point
- **Then** that point is used as the end endpoint
- **And when** Amine clicks away from every point instead
- **Then** a new point marker is created at the clicked position and used as the end endpoint

### AC-5 — A rubber band previews the line
- **Given** a start endpoint is selected and no end endpoint exists yet
- **When** Amine moves the pointer across the canvas
- **Then** a straight preview line is drawn from the start endpoint to the pointer position, updating continuously
- **And** the preview is not part of the drawing and produces no undo entry

### AC-6 — The second click commits exactly one line
- **Given** a start endpoint is selected
- **When** Amine clicks a second endpoint at a different position
- **Then** a line is committed between the two endpoints, the preview disappears, and exactly one line has been added to the drawing

### AC-7 — A zero-length line is rejected
- **Given** a start endpoint is selected
- **When** Amine clicks a position that resolves to that same point
- **Then** no line is committed, the start endpoint stays selected, and the preview continues to follow the pointer

### AC-8 — Committed lines use the configured stroke
- **Given** a line has been committed
- **When** the canvas is painted
- **Then** the line is drawn as a straight stroke in the configured line colour with the configured width, defaulting to white and 1 pixel
- **And** the stroke follows the same zoom and pan transform as point markers

### AC-9 — Large drawings stay responsive
- **Given** a drawing containing thousands of points and lines
- **When** Amine pans, zooms and moves the pointer across the canvas
- **Then** only lines intersecting the visible canvas area are painted, and interaction remains responsive

**Notes**: Reuses the existing `find_snap_target` and `SNAP_RADIUS_PX = 10` behaviour; no new snap rules are introduced. The preview and committed stroke share one styling source.

---

## LS-002 — Chain and cancel line creation

**As** Amine,
**I want** the next line to continue from the point I just used, and `Esc` to abandon a line in progress,
**so that** I can draw connected chains quickly and back out of a mistake without leaving residue.

**Acceptance Criteria**

### AC-1 — Commit chains the next line
- **Given** a line has just been committed between two endpoints
- **When** the Line tool is still active
- **Then** the line's end endpoint is preselected as the start of the next line
- **And** a rubber band from that point follows the pointer immediately

### AC-2 — Chaining shares the vertex without duplication
- **Given** a committed line whose end endpoint is preselected
- **When** Amine completes the next line
- **Then** both lines reference the same shared point, and no duplicate point marker is created at that vertex

### AC-3 — `Esc` cancels a line in progress
- **Given** a start endpoint is selected and no line has been committed yet
- **When** Amine presses `Esc`
- **Then** the start selection and rubber band are cleared, no line is added, and no undo entry is created
- **And** points created only as part of that abandoned selection remain in the drawing

### AC-4 — `Esc` with nothing in progress changes nothing
- **Given** the Line tool is active and no start endpoint is selected
- **When** Amine presses `Esc`
- **Then** the drawing and undo history are unchanged

### AC-5 — Switching tools abandons the pending line
- **Given** a start endpoint is selected
- **When** Amine selects any other tool
- **Then** the pending selection and preview are cleared and the other tool becomes active

### AC-6 — The tool remains armed after cancellation
- **Given** a line in progress was cancelled with `Esc` or by switching away and back
- **When** the Line tool is active again
- **Then** a fresh first click starts a new line with no leftover start endpoint

**Notes**: Chaining is the only reason an end endpoint becomes a new start; the tool never auto-commits without a click.

---

## LS-003 — Undo and redo a line

**As** Amine,
**I want** undo to remove the line first and then any points the line created,
**so that** I can correct a misplaced line without losing geometry I drew earlier.

**Acceptance Criteria**

### AC-1 — One undo removes a line drawn between existing points
- **Given** a line was committed between two points that already existed
- **When** Amine undoes once
- **Then** the line disappears and both points remain in the drawing

### AC-2 — Undo then reverses points created by that line
- **Given** a line was committed where the second endpoint was newly created
- **When** Amine undoes once
- **Then** the line disappears and the newly created end point remains
- **And when** Amine undoes again
- **Then** the newly created end point is removed
- **And when** Amine undoes again
- **Then** the newly created start point is removed, restoring the document to its state before the line began

### AC-3 — Redo restores the same geometry
- **Given** a line was removed by undo
- **When** Amine redoes
- **Then** the line reappears between the same two endpoints with the same identity, and any redo of created endpoints restores those exact points

### AC-4 — Redo ordering mirrors undo ordering
- **Given** a line with two created endpoints was fully undone
- **When** Amine redoes three times
- **Then** the start point, the end point and the line are restored in that order, producing a document equal to the original

### AC-5 — Undo history is cleared appropriately
- **Given** a line exists and the drawing was saved
- **When** Amine undoes the line
- **Then** the drawing is marked dirty again
- **And when** the document is replaced by opening another file
- **Then** undo no longer removes geometry from the previous document

### AC-6 — No undo entry for cancelled previews
- **Given** Amine started a line and cancelled it with `Esc` before committing
- **When** Amine checks the undo state
- **Then** only the point creation that actually happened is undoable, and the cancelled preview left no entry

**Notes**: The granularity is deliberate: line and endpoint points are separate commands. Snapped endpoints were never created, so they are not undone.

---

## LS-004 — Save and reopen drawings that contain lines

**As** Amine,
**I want** my lines to be saved with the drawing and my older drawings to keep opening,
**so that** my work survives across sessions and upgrades without manual fixes.

**Acceptance Criteria**

### AC-1 — Saving records lines
- **Given** a drawing containing points and lines
- **When** Amine saves it
- **Then** the file's document section declares version 2 and contains every point with its identifier and every line with its endpoints and cached coordinates

### AC-2 — Reopening a saved drawing restores it exactly
- **Given** a drawing containing chained lines was saved
- **When** Amine opens that file again
- **Then** all points, lines, shared endpoints and their positions are identical to what was saved, and the canvas renders the same drawing

### AC-3 — Older drawings still open
- **Given** a `.samcad` file whose document section declares version 1
- **When** Amine opens it
- **Then** the file opens without a migration prompt, every stored point is visible, and the drawing contains no lines

### AC-4 — Saving an older drawing upgrades it
- **Given** a version 1 file has been opened
- **When** Amine saves it
- **Then** the saved document section declares version 2 and reopening it yields the same points

### AC-5 — The drawing is marked dirty when lines change
- **Given** a saved drawing
- **When** Amine adds a line
- **Then** the drawing is marked dirty
- **And when** Amine saves again
- **Then** the drawing is clean, and undoing the line marks it dirty again

### AC-6 — A damaged or unsupported file fails safely
- **Given** a `.samcad` file with an unknown document version, non-finite coordinates, or a line referencing a non-existent point
- **When** Amine opens it
- **Then** a generic error is reported, the current drawing remains unchanged, and the application does not crash

**Notes**: The file envelope version stays 1; only the document schema moves to version 2, so the change is scoped to `DocumentData`.

---

# Enabler Stories

## EN-001 — Stable point identity

**As** the product (on Amine's behalf),
**I want** each point to carry a permanent identifier that lines reference instead of a list position,
**so that** lines keep pointing at the right geometry when points are inserted, reordered or removed.

**Acceptance Criteria**

### AC-1 — Identifiers are unique and monotonic
- **Given** a document with any number of points
- **When** points are added
- **Then** every point has a distinct identifier and identifiers increase monotonically within the document

### AC-2 — Identifiers are never reused for different geometry
- **Given** a point was added and then removed by undo
- **When** a different point is added afterwards
- **Then** the new point receives a fresh identifier, and redo of the removed point restores its original identifier

### AC-3 — Lines resolve by identity, not position
- **Given** a line references two point identifiers
- **When** other points are inserted or the point order changes
- **Then** the line still resolves to the same two points

### AC-4 — Missing points fall back to cached coordinates
- **Given** a line whose referenced point no longer exists
- **When** the canvas paints the line
- **Then** the line is drawn using the coordinates cached at creation time, and no placeholder point marker is drawn

### AC-5 — Equality reflects identity and lines
- **Given** two documents that differ only in point identifiers, or only in their line collection
- **When** they are compared
- **Then** they are not equal
- **And** the saved baseline used for the dirty flag includes points, identifiers and lines

**Notes**: Deletion remains unimplemented; AC-4 exists so that future deletion cannot silently corrupt lines.

---

## EN-002 — `.samcad` document migration from version 1 to 2

**As** the product (on Amine's behalf),
**I want** version 1 documents to load into the new model and version 2 documents to be strict about their contents,
**so that** upgrades never lose drawings and corrupted files never load silently.

**Acceptance Criteria**

### AC-1 — Version 1 loads with assigned identities
- **Given** a valid document section declaring version 1
- **When** it is loaded
- **Then** identifiers are assigned to all points in their stored order, the line collection is empty, and the drawing renders identically to before

### AC-2 — Version 2 loads and preserves data
- **Given** a valid document section declaring version 2
- **When** it is loaded
- **Then** point identifiers, line identifiers, endpoint references, cached coordinates and insertion order are preserved exactly

### AC-3 — Unknown versions are rejected
- **Given** a document section declaring version 3 or higher
- **When** it is loaded
- **Then** an unsupported-version error is returned and no partial document is shown

### AC-4 — Invalid content is rejected with typed errors
- **Given** a document containing non-finite coordinates, a line whose start and end reference the same point, or a line referencing a point that is absent and has no cached coordinates
- **When** it is loaded
- **Then** a typed load error is returned, the error message is generic and user-facing, and the application does not panic

### AC-5 — Unknown fields are rejected
- **Given** a version 2 document containing fields the reader does not recognise
- **When** it is loaded
- **Then** the document is rejected rather than silently accepted

### AC-6 — Migration is verified in both directions
- **Given** a version 1 file
- **When** it is opened and saved
- **Then** the output is version 2, and loading that output produces the same drawing
- **And** the same round trip holds for a drawing with chained lines

**Notes**: The envelope `samcad_version` remains 1; only `DocumentData` gains a version 2. Deserialization is typed `serde` with no `unsafe`.

---

## EN-003 — Property-based test generators and properties

**As** the product (on Amine's behalf),
**I want** generated drawings to prove the invariants of the new model,
**so that** rare combinations of points, lines and undo sequences cannot silently corrupt a drawing.

**Acceptance Criteria**

### AC-1 — Round-trip property
- **Given** any generated valid document containing points, identifiers and lines
- **When** it is converted to serializable data and back
- **Then** the resulting document equals the original in points, identifiers, lines and order

### AC-2 — Invariant properties
- **Given** any generated valid document
- **When** its line count, endpoint resolution and equality are inspected
- **Then** the line count is preserved through round-trip, every line's endpoints resolve to existing points, and documents differing in one line are unequal

### AC-3 — Stateful undo/redo property
- **Given** any generated sequence of add-point, add-line, undo and redo commands
- **When** the sequence is applied to the real document
- **Then** the observed document matches a simplified reference model after every command

### AC-4 — Generator quality
- **Given** the test suite
- **When** generators are defined for points, lines and documents
- **Then** they produce finite coordinates, distinct line endpoints and monotonic identifiers, they are shared across test modules, and no test relies on raw primitive generators for domain types

### AC-5 — Reproducibility
- **Given** a property failure
- **When** the suite reports it
- **Then** shrinking produces a minimal failing case and the seed is reported, and CI runs the property tests with the seed recorded

### AC-6 — Example tests still pin critical behaviour
- **Given** the critical journeys in LS-001 to LS-004
- **When** the test suite is reviewed
- **Then** each has explicit example-based coverage, and property tests complement rather than replace them

**Notes**: `proptest` is added as a dev-dependency; no new runtime dependency is introduced.

---

# INVEST Validation

| Story | Independent | Negotiable | Valuable | Estimable | Small | Testable |
|---|---|---|---|---|---|---|
| LS-001 | Yes — usable alone | Yes | Direct user value | Yes | Coarse but single behaviour set | Yes — kittest + unit |
| LS-002 | Yes — builds on LS-001 only | Yes | Direct user value | Yes | Yes | Yes — kittest |
| LS-003 | Yes — needs LS-001 | Yes | Direct user value | Yes | Yes | Yes — command + kittest |
| LS-004 | Yes — needs model | Yes | Direct user value | Yes | Yes | Yes — round-trip + PBT |
| EN-001 | Yes — foundational | Limited (schema fixed by requirements) | Indirect (correct lines) | Yes | Yes | Yes — unit + PBT |
| EN-002 | Yes — needs EN-001 | Limited (format fixed) | Indirect (old files open) | Yes | Yes | Yes — migration tests |
| EN-003 | Yes — needs model | Yes | Indirect (confidence) | Yes | Yes | Yes — PBT |

Dependencies (not a violation of independence, merely ordering): LS-001 precedes LS-002 and LS-003; EN-001 precedes LS-003, LS-004 and EN-002.

---

# Requirement Coverage

| Requirement | Covered by |
|---|---|
| FR-1 Tool activation | LS-001 AC-1 |
| FR-2 First endpoint | LS-001 AC-2, AC-3 |
| FR-3 Second endpoint | LS-001 AC-4, AC-6, AC-7 |
| FR-4 Preview | LS-001 AC-5 |
| FR-5 Chaining | LS-002 AC-1, AC-2 |
| FR-6 Stable identity | EN-001, LS-002 AC-2 |
| FR-7 Line entity + fallback | EN-001 AC-4 |
| FR-8 Persistence/migration | LS-004, EN-002 |
| FR-9 Undo granularity | LS-003 |
| FR-10 Rendering/config | LS-001 AC-8 |
| FR-11 Dirty flag | LS-003 AC-5, LS-004 AC-5, EN-001 AC-5 |
| DM-1 Point identity | EN-001 AC-1, AC-2 |
| DM-2 Line entity | EN-001 AC-3, AC-4, EN-002 AC-2 |
| DM-3 Schema v2 | LS-004 AC-1, EN-002 AC-1, AC-2, AC-5 |
| DM-4 Load validation | LS-004 AC-6, EN-002 AC-4 |
| NFR-1 Performance | LS-001 AC-9 |
| NFR-2 Usability | LS-001 AC-5, LS-002 AC-3, AC-4 |
| NFR-3 Reliability | LS-004 AC-6, EN-002 AC-3, AC-4 |
| NFR-4 Maintainability | EN-001 (model + commands), layering unchanged |
| NFR-5 Security | EN-002 AC-4, AC-5 (typed deserialization, generic errors) |
| NFR-6 Testing | EN-001, EN-002, EN-003, LS-003 AC-6 |
| NFR-7 Backward compatibility | LS-004 AC-3, AC-4, EN-002 AC-1 |

No requirement from the approved baseline is left without a story or scenario.
