# Application Design Plan

**Feature**: Line creation between two points
**Stage**: INCEPTION - Application Design
**Inputs**: `requirements.md` (approved), `stories.md` (approved), `personas.md`, `execution-plan.md`
**Date**: 2026-12-13T18:04:01Z

---

## Scope

High-level component identification and interface design only. Business rules are detailed in Functional Design per unit; this plan fixes component boundaries, method contracts, orchestration and dependencies.

Existing architecture is hexagonal inside a single crate (`core` → `presentation` → `application` → `adapters`, with `main.rs` as composition root). This design extends existing components rather than introducing new layers.

---

## Execution Steps

- [x] 1. Confirm component boundaries and responsibilities for the line feature
- [x] 2. Define method signatures and input/output contracts
- [x] 3. Define interaction orchestration for a click-to-line sequence
- [x] 4. Define dependency relationships and data flow
- [x] 5. Collect design answers from the user
- [x] 6. Resolve any ambiguity and follow up
- [x] 7. Write `components.md`
- [x] 8. Write `component-methods.md`
- [x] 9. Write `services.md`
- [x] 10. Write `component-dependency.md`
- [x] 11. Write consolidated `application-design.md`
- [x] 12. Validate design completeness and consistency

---

## Mandatory Artifacts

- [x] `aidlc-docs/inception/application-design/components.md`
- [x] `aidlc-docs/inception/application-design/component-methods.md`
- [x] `aidlc-docs/inception/application-design/services.md`
- [x] `aidlc-docs/inception/application-design/component-dependency.md`
- [x] `aidlc-docs/inception/application-design/application-design.md`

---

## Design Options and Trade-offs

### Point identity representation

- **A) Identifier inside the entity** — `Point { id: PointId, x: f64, y: f64 }`. Simple, serializes naturally, equality includes identity. Risk: every `Point` construction now needs an id.
- **B) Parallel collection** — `Document { points: Vec<(PointId, Point)> }`. Keeps `Point` a pure coordinate value, but every iteration unwraps a tuple and existing call sites (`for_each_point`, painting) change shape.
- **C) Side map** — `Document { points: Vec<Point>, ids: HashMap<usize, PointId> }`. Least invasive initially, most fragile: indices shift on insert/remove, which is exactly the bug identity is meant to prevent.

### Pending line draft ownership

- **A) Presentation-owned draft value** — `LineDraft` in `presentation::canvas`, held in `SamcadApp`. Pure and testable; the adapter only stores it.
- **B) Application-owned draft** — `DrawingController` tracks the pending start. Centralizes state but mixes transient UI gesture state into the document controller.
- **C) Adapter-owned ad-hoc fields** — `SamcadApp` stores `Option<PointId>` directly. Fastest, but gesture rules spread into the UI code and become hard to unit test.

### Canvas action contract

- **A) Extend `CanvasAction`** — add line-specific variants carrying the endpoint and whether it came from a snap. Keeps one entry point for click semantics.
- **B) Separate line function** — `line_click_action(...)` alongside the existing function. Isolates the new behaviour but duplicates snapping/resolution logic.
- **C) Return a gesture enum from one function** — supersede `CanvasAction` with `CanvasInteraction`. Cleanest long-term, largest diff now.

### Identifier allocation and persistence

- **A) Counters persisted in the document schema** — `next_point_id`, `next_line_id`. Guarantees identity is never reused even after deletions and saves.
- **B) Derive on load as `max(id) + 1`** — no schema fields, but a deleted maximum identifier can be handed to new geometry, silently re-binding a line that fell back to cached coordinates.

### Load validation placement

- **A) In `core::format` as `DocumentData::validate`** — domain rule lives with the schema, callable from loaders and tests.
- **B) In `application::load`** — keeps `format` as pure data, but validation becomes an application concern and is skipped by other consumers.
- **C) In `Document::from_data`** — validation happens on every conversion, including tests that intentionally build odd documents.

---

## Questions

Please answer each question by writing the letter after the `[Answer]:` tag. If no option fits, choose the last option and describe your preference on the same line.

## Question 1
How should point identity be represented in the domain model?

A) Identifier inside the entity — `Point { id, x, y }`

B) Parallel collection — `Document` stores `(PointId, Point)` pairs

C) Side map from list index to identifier

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 2
How should a line be modelled?

A) `Line { id, start_point_id, end_point_id, start_cached: Point, end_cached: Point }` — identity references plus cached coordinates for the fallback rule

B) `Line { id, start: EndpointRef, end: EndpointRef }` where `EndpointRef` is an enum of `Point(PointId)` or `Cached(Point)`

C) `Line { id, start: Point, end: Point }` with no point references (lines become independent once created)

X) Other (please describe after [Answer]: tag below)

[Answer]: C

## Question 3
Where should the pending line selection (the first endpoint waiting for a second click) live?

A) In `presentation::canvas` as a `LineDraft` value, stored by `SamcadApp`

B) In `application::DrawingController` alongside the document

C) As ad-hoc `Option<PointId>` fields in `SamcadApp`

X) Other (please describe after [Answer]: tag below)

[Answer]: X it should live as close as possible of the line and it should not live after the line creation

## Question 4
How should new point and line identifiers be allocated across save/load cycles?

A) Persist `next_point_id` and `next_line_id` in the document schema, so identifiers are never reused

B) Derive the next identifier on load as the maximum existing identifier plus one

C) Use a random identifier per entity (UUID-style)

X) Other (please describe after [Answer]: tag below)

[Answer]: C

## Question 5
How should the click semantics interface evolve?

A) Extend `CanvasAction` with line-specific variants that carry the endpoint and whether it came from a snap

B) Add a separate `line_click_action` function beside the existing `click_action`

C) Replace `CanvasAction` with a broader `CanvasInteraction` enum covering points and lines

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 6
Where should validation of a loaded document (non-finite coordinates, dangling line references, missing cached coordinates) live?

A) `core::format::DocumentData::validate`, called by the loader

B) `application::load`, before constructing the document

C) `core::document::Document::from_data`, applied to every conversion

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 7
Should line rendering reuse the point culling approach (visible-rect test before painting), and how should the preview be layered?

A) Cull lines by visible rectangle exactly like points; preview painted in the same layer after committed lines

B) No culling for lines in this iteration; preview painted in a foreground layer

C) Cull lines only above a size threshold; preview painted only on pointer movement frames

X) Other (please describe after [Answer]: tag below)

[Answer]: what is culling

---

## Consistency Checks (applied at artifact generation)

- Every new method traces to a story acceptance criterion or a requirement identifier.
- No dependency may point outwards: `core` gains no UI, config or filesystem knowledge.
- The composition root remains the only place that knows concrete adapters.
- Public API of `core` stays free of `egui` types; configuration types stay in `adapters`.
- Naming matches existing conventions (`add_point`, `for_each_point`, `Command`, `*Data` serialization structs).

---

## Final Answers (2026-12-13T18:09:00Z)

Original questions:
1 = A, 5 = A, 6 = A.

Clarification round (`application-design-clarification.md`):
- A (line model) = A — identity references plus cached coordinates
- B (identifier allocation) = A — persisted monotonic counters
- C (draft ownership) = A — `LineDraft` in `presentation::canvas`, owned by `SamcadApp`
- D (rendering) = A — cull lines like points, preview painted in the same layer

Design artifacts generated accordingly.
