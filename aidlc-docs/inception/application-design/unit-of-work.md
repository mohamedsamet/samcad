# Unit of Work — Line Creation

**Feature**: Line creation between two points
**Stage**: INCEPTION - Units Generation
**Approved decomposition**: One unit (answer Q1 = C), enablers included with their owning code (Q2 = A), sequential integration (Q3 = A), per-unit quality gate (Q4 = A), CI additions at Build and Test (Q5 = B)
**Date**: 2026-12-13T18:22:58Z

---

## Unit 1 — Line Creation (whole feature)

### Classification

| Attribute | Value |
|---|---|
| Unit ID | U1 |
| Type | Unit of work in a single-crate monolith (not a deployable service) |
| Scope | Complete line-creation feature across all four layers |
| Dependencies on other units | None — this is the only unit |
| Deployment boundary | The existing desktop binary; no new deployable |
| Owner | Solo maintainer (single sequential execution) |

### Responsibility

Deliver the approved feature end to end: line creation between two points with snapping, rubber-band preview, chaining, cancellation, three-step undo, stable point identity, version 2 persistence with version 1 migration, configurable stroke rendering, and the associated unit, UI and property-based tests.

### Included components

| Layer | Components |
|---|---|
| `core` | `Coords`, `PointId`, `LineId`, `Point`, `LineEndpoint`, `Line`, `Document`, `DocumentData` v2, `DocumentDataError`, `AddPointCommand`, `AddLineCommand`, `DrawingUseCase` |
| `presentation` | `LineDraft`, `CanvasAction`, `click_action`, `SnapTarget`, `find_snap_target` reuse |
| `application` | `DrawingController`, `LoadController`, `SaveController` |
| `adapters` | `ui::canvas`, `ui::app`, `GraphicsConfig`, `config/samcad.env` keys |
| Tests | unit tests, `proptest` suite, `tests/ui_kittest` journeys |
| CI | dependency vulnerability scan and property-test seed logging (added during Build and Test, per answer Q5 = B) |

### Stories in scope

All seven approved stories: LS-001, LS-002, LS-003, LS-004, EN-001, EN-002, EN-003. Mapping detail is in `unit-of-work-story-map.md`.

### Internal build order

Although there is one unit, the code is built in dependency order so the crate compiles at every step:

1. `core::document` — `Coords`, identifiers, `Point`, `LineEndpoint`, `Line`, `Document` mutation and resolution
2. `core::format` — `DocumentData` version 2, validation, `migrate_v1`
3. `core::command` — updated `AddPointCommand`, new `AddLineCommand`
4. `core::ports` — extended `DrawingUseCase`
5. `application` — `DrawingController` baseline, `LoadController` validation/migration, `SaveController` output
6. `presentation::canvas` — `LineDraft`, action enum, click semantics, snap target
7. `adapters::config` — line colour and width
8. `adapters::ui` — painting, culling, preview, input wiring, `Esc`, tool switching
9. Tests — unit, property, headless UI; CI additions in Build and Test

### Definition of Done

- Every acceptance criterion in the seven stories is demonstrably satisfied.
- `cargo fmt --all --check` passes.
- `cargo clippy --all-targets --locked -- -D warnings` passes with no new allowances.
- `cargo build --locked --all-targets` succeeds.
- `cargo test --locked` passes, including the `proptest` suite and `egui_kittest` journeys.
- The existing 80% coverage gate still passes.
- A version 1 `.samcad` fixture opens unchanged; a version 2 save round-trips losslessly.
- No new runtime dependency is introduced (`proptest` is dev-only).
- No `unsafe` code is added.

### Quality gate (applies at the end of this unit)

Per answer Q4 = A, the unit is not complete until formatting, clippy, build, and the unit plus property tests pass. The UI journeys and CI additions complete during Build and Test, which is part of the same unit's delivery.

### Explicitly out of scope

Point or line deletion, editing or selection; snapping to anything other than points; other geometry; styling UI; layers; changing the envelope file version; operations/deployment work.

### Code organization strategy

Not applicable: brownfield project with an established structure (hexagonal layers under `src/core`, `src/presentation`, `src/application`, `src/adapters`, composition root in `src/main.rs`, tests under `tests/`). New code follows that layout; no restructuring is planned.

---

## Notes and Accepted Risks

- **Single unit** means one pass through the per-unit construction loop (Functional Design → NFR Requirements → NFR Design → Code Generation), with no intermediate integration boundary. Mitigation: the internal build order above keeps the crate compiling and tested at each step, and the schema work comes first.
- **CI additions deferred (Q5 = B)** leave SECURITY-10 (dependency scan) and PBT-08 (CI seed logging) unresolved until Build and Test. This is recorded as a deliberate sequencing choice, not a waiver: both are mandatory deliverables of Build and Test and must be verified before the workflow can close.
- **Sequential execution (Q3 = A)** has no practical effect beyond ordering, because there is one unit and one maintainer.
