# Unit of Work Plan

**Feature**: Line creation between two points
**Stage**: INCEPTION - Units Generation (Part 1: Planning)
**Date**: 2026-12-13T18:19:44Z
**Inputs**: `requirements.md`, `stories.md`, `application-design/` (5 artifacts), `execution-plan.md`

---

## Context

- **System type**: Single-crate desktop application (hexagonal architecture). There is no independently deployable service, so "unit" means *unit of work*, not a deployable.
- **Stories to assign**: LS-001, LS-002, LS-003, LS-004 (journey) and EN-001, EN-002, EN-003 (enabler) — seven in total.
- **Constraint**: `core` must compile and be tested before UI code can be validated; the adapter depends on presentation and application.

### Category applicability (evaluated)

| Category | Applicability | Evidence |
|---|---|---|
| Story grouping | Applicable | Seven stories spread across four layers and three enablers |
| Dependencies | Applicable | `core` → `application` → `adapters`; schema must precede persistence and UI |
| Team alignment | **Not applicable** | Solo-maintainer project; no parallel ownership or hand-off boundaries to model. Units are sequenced for one developer, so team structure cannot influence boundaries |
| Technical considerations | Applicable | Persisted schema migration, CI quality gates, property-test execution |
| Business domain | **Not applicable** | One bounded context (2D drawing editor); no subdomain split exists |
| Code organization (greenfield multi-unit) | **Not applicable** | Brownfield single crate; structure already fixed by the existing hexagon |

---

## Proposed Decomposition (pending answers)

### Unit 1 — Line domain and persistence

- **Scope**: `core::document` (`Coords`, `PointId`, `LineId`, `Point`, `Line`, `Document` changes), `core::format` (version 2, validation, migration), `core::command` (`AddPointCommand` update, `AddLineCommand`), `core::ports`, `application::drawing`, `application::load`, `application::save`.
- **Stories**: EN-001, EN-002, EN-003 (generators and model-level properties), plus the model-side acceptance of LS-003 and LS-004.
- **Definition of done**: crate compiles; document, migration and command tests green; round-trip and stateful property tests green; version 1 fixture loads.
- **Why first**: every later layer consumes these types; the schema must exist before the UI can persist lines.

### Unit 2 — Line interaction and rendering

- **Scope**: `presentation::canvas` (`LineDraft`, `CanvasAction`, `click_action`, `SnapTarget`), `adapters::ui::canvas`, `adapters::ui::app`, `adapters::config`, `tests/ui_kittest`, CI additions.
- **Stories**: LS-001, LS-002, LS-003 and LS-004 end-to-end acceptance, EN-003 UI-independent coverage already in Unit 1.
- **Definition of done**: full test suite green including `egui_kittest` journeys; config parsing verified; fmt, clippy, build gates pass; dependency scan and PBT seed logging in CI.
- **Why second**: depends on Unit 1's types and commands.

---

## Execution Steps

- [x] 1. Confirm decomposition approach and answers to the questions below
- [x] 2. Analyze answers for ambiguity; issue follow-ups if needed
- [x] 3. Write `aidlc-docs/inception/application-design/unit-of-work.md`
- [x] 4. Write `aidlc-docs/inception/application-design/unit-of-work-dependency.md`
- [x] 5. Write `aidlc-docs/inception/application-design/unit-of-work-story-map.md`
- [x] 6. Validate unit boundaries (no story split across units inconsistently, no dependency cycle)
- [x] 7. Ensure every story is assigned to at least one unit
- [x] 8. Update `aidlc-state.md` and append the audit entry

---

## Mandatory Artifacts

- [x] `unit-of-work.md` — unit definitions and responsibilities
- [x] `unit-of-work-dependency.md` — dependency matrix and sequencing
- [x] `unit-of-work-story-map.md` — story-to-unit mapping
- [x] Validation record for boundaries and full story assignment
- Code organization strategy: not applicable (brownfield, structure fixed by existing hexagon)

---

## Options and Trade-offs

### Grouping strategy

- **A) Domain-first, two units** (proposed above) — model/persistence, then interaction/rendering. Each unit ends compilable and tested.
- **B) Three units** — adds a separate quality/hardening unit for CI and cross-cutting tests. More checkpoints, more planning overhead, and test work is naturally coupled to the code it covers.
- **C) One unit** — the whole feature at once. Simplest plan, but no intermediate verification boundary on the schema change, which is the riskiest part.
- **D) Story-per-unit** — seven units. Excessive ceremony for one feature; each unit would be too small to produce a verifiable outcome.

### Enabler assignment

- **A) Each enabler belongs to the unit owning the code it protects** — EN-001 and EN-002 in Unit 1, EN-003 generators and model properties in Unit 1 with UI-independent coverage. UI journey coverage stays in Unit 2.
- **B) All enablers in a trailing quality unit** — cleanly separates "quality work", but delays discovery of schema defects until after the UI is written.
- **C) All enablers in the last unit** — same drawback as B, plus dependency inversion.

### Integration approach

- **A) Sequential, shared crate, green build after each unit** — Unit 2 starts only when Unit 1 is green.
- **B) Parallel with feature flags or stubs** — faster wall-clock time with multiple developers; meaningless for a solo maintainer and risky for a schema migration.
- **C) Single big-bang merge** — no intermediate integration signal.

### Per-unit quality gates

- **A) Each unit passes formatting, clippy, build, its unit and property tests before the next begins**
- **B) Tests only at Build and Test** — shorter per-unit loop, but defects surface late against a larger diff.
- **C) Tests per story** — finest signal, redundant ceremony where several stories touch the same module.

### CI changes timing

- **A) CI additions (dependency vulnerability scan, PBT seed logging) land with Unit 1**, when the property tests first exist
- **B) Defer CI additions to Build and Test** — acceptable, but leaves SECURITY-10 unresolved until the end
- **C) Defer to a follow-up story** — would leave an applicable security rule non-compliant

---

## Questions

Please answer each question by writing the letter after the `[Answer]:` tag. If no option fits, choose the last option and describe your preference on the same line.

## Question 1
Which decomposition strategy should be used?

A) Domain-first, two units — model/persistence, then interaction/rendering

B) Three units — model/persistence, interaction/rendering, quality hardening

C) One unit — implement the whole feature in a single unit

D) Story-per-unit — seven units

X) Other (please describe after [Answer]: tag below)

[Answer]: C

## Question 2
Where should the enabler stories (EN-001, EN-002, EN-003) live?

A) With the unit that owns the code they protect — EN-001 and EN-002 in the domain unit, EN-003's model properties there too

B) In a separate quality unit at the end

C) In the final unit, regardless of ownership

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 3
How should the units be sequenced and integrated?

A) Sequential — the next unit starts only when the previous one builds and passes its tests

B) Parallel with stubs — units developed concurrently and merged later

C) Single big-bang merge at the end

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 4
What quality gate applies at the end of each unit?

A) Formatting, clippy, build, and that unit's unit + property tests must pass

B) All tests run only at the Build and Test stage

C) A test must be added and pass per story

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 5
When should the CI additions (dependency vulnerability scan, property-test seed logging) be added?

A) In the first unit, alongside the property tests

B) In the Build and Test stage, once all code exists

C) In a follow-up story after this feature

X) Other (please describe after [Answer]: tag below)

[Answer]: B
