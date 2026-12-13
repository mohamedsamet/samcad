# Application Design — Consolidated

**Feature**: Line creation between two points
**Stage**: INCEPTION - Application Design
**Status**: Awaiting approval
**Inputs**: `requirements.md`, `stories.md`, `execution-plan.md`, `application-design-plan.md` (answers), `application-design-clarification.md` (answers)

This document consolidates `components.md`, `component-methods.md`, `services.md` and `component-dependency.md`. Those files remain the detailed references.

---

## 1. Design Decisions

Answers were collected in two rounds because the first round contained two contradictions and one ambiguity. Final decisions:

| # | Decision | Choice | Consequence |
|---|---|---|---|
| 1 | Point identity representation | Identifier inside the entity — `Point { id, coords }` | Coordinates split into a `Coords` value object so camera math and clicks stay identity-free |
| 2 | Line model | Identity references plus cached coordinates | Lines follow their points; dangling references fall back to cached coordinates |
| 3 | Draft ownership | `presentation::canvas::LineDraft`, owned by `SamcadApp` | Gesture rules stay pure and testable; cleared on commit and re-seeded for chaining |
| 4 | Identifier allocation | Persisted monotonic counters (`next_point_id`, `next_line_id`) | Identity is never reused, even across save/load and undo |
| 5 | Click contract | Extend `CanvasAction` with line intents | One entry point for click semantics; no duplicate snapping logic |
| 6 | Validation location | `core::format::DocumentData::validate` | Domain rule travels with the schema and is reusable by any consumer |
| 7 | Rendering | Cull lines like points; preview painted in the same layer after committed lines | Consistent performance policy and one stroke configuration source |

Decisions 2 and 4 confirm the approved requirements (FR-6, FR-7, DM-1, DM-3) rather than replacing them.

---

## 2. Architecture Overview

The feature stays inside the existing hexagonal structure:

- **core** owns identity, geometry, commands, schema and validation. It remains free of UI, configuration and I/O.
- **presentation** owns click semantics, snapping and the pending-line draft. It imports only `core`.
- **application** orchestrates document mutation, history and persistence.
- **adapters** own egui painting, input wiring and configuration.
- **main.rs** remains the composition root.

No new module root, crate, service process or dependency injection framework is introduced.

### New types at a glance

```rust
// core::document
pub struct Coords { pub x: f64, pub y: f64 }
pub struct PointId(pub u64);
pub struct LineId(pub u64);
pub struct Point { pub id: PointId, pub coords: Coords }
pub struct LineEndpoint { pub point: PointId, pub cached: Coords }
pub struct Line { pub id: LineId, pub start: LineEndpoint, pub end: LineEndpoint }

// presentation::canvas
pub struct LineDraft { start: Option<PointId> }
pub enum CanvasAction {
    AddPoint(Coords),
    BeginLine { start: PointId },
    CreateAndBeginLine(Coords),
    CompleteLine { start: PointId, end: PointId },
    CreateAndCompleteLine { start: PointId, coords: Coords },
}

// core::format
pub struct DocumentData {
    pub version: u32,          // 2
    pub next_point_id: u64,
    pub next_line_id: u64,
    pub points: Vec<PointData>,
    pub lines: Vec<LineData>,
}
```

---

## 3. Responsibilities by Component

| Component | Responsibility | Does not |
|---|---|---|
| `Document` | Identity allocation, geometry storage, endpoint resolution, data conversion | Paint, read files, know the tool |
| `DocumentData` | Versioned contract, validation, v1 migration | Mutate a live document |
| `AddPointCommand` / `AddLineCommand` | Reversible single-step mutations | Create the counterpart entity |
| `DrawingUseCase` | Driving port for mutation and read iteration | Leak egui types |
| `LineDraft` | Remember the pending start | Allocate identifiers or paint |
| `click_action` | Decide intent from tool, draft, snap and position | Mutate the document |
| `DrawingController` | Execute commands, hold history and baseline | Hold gesture state |
| `LoadController` / `SaveController` | Persist and restore with validation and migration | Bypass validation |
| `ui::canvas` | Paint committed geometry and preview, cull | Change document state |
| `SamcadApp` | Wire input, draft, tool and use cases | Construct domain entities directly |
| `GraphicsConfig` | Stroke and marker settings with defaults | Know about documents |

---

## 4. Interaction Design

### Committed line flow

1. Pointer position → `find_snap_target` (10 px radius) → optional `SnapTarget { id, coords }`.
2. `click_action(tool, draft, snapped_id, world)` → intent.
3. Adapter creates a point only when the intent carries coordinates, then calls `add_line` when completing.
4. `add_line` rejects missing or identical endpoints, so no zero-length line reaches the document.
5. After a commit, `draft.complete_with(end)` clears and re-seeds, which is what produces chaining.

### Undo granularity

- Points created during selection are separate commands ahead of the line command.
- Undo order: line → created end point → created start point.
- Redo restores the same identifiers; counters never rewind.

### Persistence

- Save writes document version 2; the envelope version stays 1.
- Load accepts 1 and 2; version 1 migrates by assigning sequential identifiers and an empty line list.
- Validation rejects non-finite coordinates, zero-length lines, dangling endpoints without cached coordinates, duplicate identifiers and inconsistent counters.

---

## 5. Dependency Summary

- `core::document` → `core::format` (data types only)
- `core::command` → `core::document`
- `presentation::canvas` → `core::document`, `core::ports`
- `application::*` → `core`, `presentation::canvas::Camera`
- `adapters::*` → inner layers plus `egui`
- `tests` → any layer

Boundary checks pass: no outward dependency from `core`, no `egui` in `presentation`, no circular modules. Full matrix and graphs are in `component-dependency.md`.

---

## 6. Cross-Cutting Compliance

| Concern | Design response |
|---|---|
| Security (SECURITY-13, -15) | Typed `serde` with `deny_unknown_fields`, explicit validation, typed errors, no `unsafe`, generic user messages |
| Security (SECURITY-10) | `proptest` is dev-only; dependency scan carried to Build and Test |
| Resiliency (RESILIENCY-10, -12) | Local file access only, `Result`-returning port, no unbounded waits; user-owned files remain the backup mechanism |
| PBT (PBT-01 … -10) | Properties identified in Functional Design; `proptest` selected; generators and stateful sequences planned |
| Maintainability (NFR-4) | Layering preserved; one aggregate owns identity and geometry invariants |
| Performance (NFR-1) | Segment culling identical to point culling; preview allocates no document state |

Rules marked N/A in `requirements.md` remain N/A; nothing in this design changes their applicability.

---

## 7. Risks Revisited

| Risk | Design mitigation |
|---|---|
| Identity ripple through equality and dirty checks | `Coords` separates coordinates from identity; baseline stores a full `Document` |
| Migration regressions | Single validation pass plus explicit `migrate_v1`; fixtures in unit tests and round-trip properties |
| Undo ordering surprises | Command-per-mutation preserved; three-step order documented and covered by stateful PBT |
| UI test fragility | Draft state is pure and testable without egui; kittest asserts document state, not pixel output |
| Identifier reuse after deletion | Counters persist in the schema and are validated as greater than the maximum present |

---

## 8. Artifact Index

| Artifact | Content |
|---|---|
| `components.md` | 18 components with purpose, responsibilities and boundaries |
| `component-methods.md` | Rust signatures and per-method contracts |
| `services.md` | Five services, orchestration flows, draft state machine, error handling |
| `component-dependency.md` | Dependency matrix, graph, sequence diagrams, coupling assessment |
| `application-design.md` | This consolidated view |

---

## 9. Consistency Validation

- [x] Every component maps to at least one story or requirement identifier
- [x] All 11 functional requirements have a designated component or service path
- [x] All 4 data requirements (DM-1 … DM-4) are represented in `DocumentData` and validation
- [x] All 7 NFRs have a design response (performance, usability, reliability, maintainability, security, testing, compatibility)
- [x] No method mutates the document outside a `Command`
- [x] No identifier is allocated outside `Document`
- [x] The preview cannot enter persistence or undo history
- [x] Naming follows existing conventions (`add_*`, `for_each_*`, `*Data`, `Command`)
