# Execution Plan

**Feature**: Line creation between two points
**Generated**: 2026-12-13T18:03:00Z
**Workflow**: AI-DLC (brownfield)

---

## Detailed Analysis Summary

### Transformation Scope (Brownfield)

- **Transformation Type**: Single-crate, multi-module feature change — no architectural transformation, no infrastructure change.
- **Primary Changes**: New line entity with stable point identity; `DocumentData` version 2 with v1 migration; click-sequence state machine in the canvas presentation; rubber-band rendering and configurable stroke; line creation as an undoable command; dirty-baseline coverage; new unit, UI and property-based tests.
- **Related Components**: `core` (`document`, `command`, `format`), `presentation` (`canvas`), `application` (`drawing`, `save`, `load`), `adapters` (`ui/canvas`, `ui/app`, `config`), `tests/ui_kittest`, `.github/workflows/ci.yml`, `config/samcad.env`.

### Change Impact Assessment

| Area | Impact |
|---|---|
| User-facing changes | Yes — new line tool behaviour, preview, chaining and cancellation |
| Structural changes | No — hexagonal layering and crate structure unchanged |
| Data model changes | Yes — point identifiers, line entity, `DocumentData` version 2 |
| API changes | No external API; internal port traits and `CanvasAction` gain new members |
| NFR impact | Yes — interactive performance of line rendering, input validation on load, expanded test strategy (PBT), CI supply-chain scan |

### Component Relationships

```text
core::format  --->  core::document  --->  core::command
                        |                      |
                        v                      v
              application::drawing  <---  application::save / load
                        ^
                        |
              presentation::canvas  --->  adapters::ui::canvas
                                               |
                                               v
                                      adapters::config (GraphicsConfig)
```

- **Primary Component**: `core` — entity, identity and schema changes originate here.
- **Shared Components**: `core::format` (schema), `presentation::canvas` (click semantics), `adapters::config` (stroke settings).
- **Dependent Components**: `application` (controllers), `adapters::ui` (painting and input), `tests/ui_kittest`.
- **Supporting Components**: CI workflow (proptest execution, dependency scan), `config/samcad.env` defaults.

| Component | Change Type | Reason | Priority |
|---|---|---|---|
| `core::document` | Major | Point identity, line entity | Critical |
| `core::format` | Major | Document schema v2 | Critical |
| `core::command` | Major | Line command | Critical |
| `presentation::canvas` | Major | Click actions, preview state | Critical |
| `adapters::ui::canvas` | Major | Painting, rubber band, snap reuse | Critical |
| `adapters::ui::app` | Minor | Pending-line state plumbing, `Esc` handling | Important |
| `adapters::config` | Minor | Line colour/width settings | Important |
| `application::drawing` | Minor | Add-line use case, baseline coverage | Critical |
| `application::load` | Minor | Version-aware validation and migration | Critical |
| `tests/ui_kittest` | Minor | New interaction scenarios | Important |
| CI workflow | Minor | PBT execution, dependency scan | Important |

### Risk Assessment

- **Risk Level**: Medium — one cohesive feature, but it touches the persisted format and identity model; mistakes would surface as corrupt or misattached geometry.
- **Rollback Complexity**: Easy — a single commit series, no data migration executed in-place; version 2 files are additive and version 1 remains readable by the current build.
- **Testing Complexity**: Moderate — requires unit, headless UI and property-based coverage plus a migration fixture.

---

## Workflow Visualization

```mermaid
flowchart TD
    Start(["User Request"])

    subgraph INCEPTION["INCEPTION PHASE"]
        WD["Workspace Detection<br/><b>COMPLETED</b>"]
        RE["Reverse Engineering<br/><b>COMPLETED</b>"]
        RA["Requirements Analysis<br/><b>COMPLETED</b>"]
        US["User Stories<br/><b>COMPLETED</b>"]
        WP["Workflow Planning<br/><b>IN PROGRESS</b>"]
        AD["Application Design<br/><b>EXECUTE</b>"]
        UG["Units Generation<br/><b>EXECUTE</b>"]
    end

    subgraph CONSTRUCTION["CONSTRUCTION PHASE"]
        FD["Functional Design<br/><b>EXECUTE</b>"]
        NFRA["NFR Requirements<br/><b>EXECUTE</b>"]
        NFRD["NFR Design<br/><b>EXECUTE</b>"]
        ID["Infrastructure Design<br/><b>SKIP</b>"]
        CG["Code Generation<br/><b>EXECUTE</b>"]
        BT["Build and Test<br/><b>EXECUTE</b>"]
    end

    subgraph OPERATIONS["OPERATIONS PHASE"]
        OPS["Operations<br/><b>PLACEHOLDER</b>"]
    end

    AR["Archive and Reset<br/><b>EXECUTE</b>"]

    Start --> WD --> RE --> RA --> US --> WP --> AD --> UG --> FD
    FD --> NFRA --> NFRD --> CG --> BT --> AR --> End(["Complete"])
    ID -.-> CG
    BT -.-> OPS

    style WD fill:#4CAF50,stroke:#1B5E20,stroke-width:3px,color:#fff
    style RE fill:#4CAF50,stroke:#1B5E20,stroke-width:3px,color:#fff
    style RA fill:#4CAF50,stroke:#1B5E20,stroke-width:3px,color:#fff
    style US fill:#4CAF50,stroke:#1B5E20,stroke-width:3px,color:#fff
    style WP fill:#4CAF50,stroke:#1B5E20,stroke-width:3px,color:#fff
    style AD fill:#FFA726,stroke:#E65100,stroke-width:3px,color:#000
    style UG fill:#FFA726,stroke:#E65100,stroke-width:3px,color:#000
    style FD fill:#FFA726,stroke:#E65100,stroke-width:3px,color:#000
    style NFRA fill:#FFA726,stroke:#E65100,stroke-width:3px,color:#000
    style NFRD fill:#FFA726,stroke:#E65100,stroke-width:3px,color:#000
    style ID fill:#BDBDBD,stroke:#424242,stroke-width:2px,stroke-dasharray: 5 5,color:#000
    style CG fill:#4CAF50,stroke:#1B5E20,stroke-width:3px,color:#fff
    style BT fill:#4CAF50,stroke:#1B5E20,stroke-width:3px,color:#fff
    style AR fill:#FFA726,stroke:#E65100,stroke-width:3px,color:#000
    style OPS fill:#BDBDBD,stroke:#424242,stroke-width:2px,stroke-dasharray: 5 5,color:#000
    style Start fill:#CE93D8,stroke:#6A1B9A,stroke-width:3px,color:#000
    style End fill:#CE93D8,stroke:#6A1B9A,stroke-width:3px,color:#000
    linkStyle default stroke:#333,stroke-width:2px
```

### Text Alternative

```text
INCEPTION
  Workspace Detection ..... COMPLETED
  Reverse Engineering ..... COMPLETED
  Requirements Analysis ... COMPLETED
  User Stories ............ COMPLETED
  Workflow Planning ....... IN PROGRESS
  Application Design ...... EXECUTE
  Units Generation ........ EXECUTE

CONSTRUCTION (per unit loop)
  Functional Design ....... EXECUTE
  NFR Requirements ........ EXECUTE
  NFR Design .............. EXECUTE
  Infrastructure Design ... SKIP
  Code Generation ......... EXECUTE
  Build and Test .......... EXECUTE

OPERATIONS
  Operations .............. PLACEHOLDER (not executed)

FINAL
  Archive and Reset ....... EXECUTE
```

---

## Phases to Execute

### INCEPTION PHASE

- [x] Workspace Detection (COMPLETED)
- [x] Reverse Engineering (COMPLETED — 8 artifacts + metadata)
- [x] Requirements Analysis (COMPLETED — `requirements.md` approved)
- [x] User Stories (COMPLETED — 7 stories, 1 persona, approved)
- [x] Execution Plan (this document)
- [ ] Application Design — **EXECUTE**
  - **Rationale**: New domain entity, new command, new `CanvasAction` variants, new configuration fields and a pending-selection state machine. Method signatures and state transitions need definition before coding even though no new component boundaries appear.
- [ ] Units Generation — **EXECUTE**
  - **Rationale**: A new persisted schema plus a cross-layer behaviour means the work needs explicit units with dependency order, so each unit can complete design plus code before the next begins.

### CONSTRUCTION PHASE

- [ ] Functional Design — **EXECUTE**
  - **Rationale**: Business rules need pinning: snap-or-create, same-point rejection, chaining, three-step undo, migration options. PBT-01 also requires a "Testable Properties" section per unit.
- [ ] NFR Requirements — **EXECUTE**
  - **Rationale**: Performance of line culling, input validation on load, and the PBT framework selection (`proptest`) must be agreed before design.
- [ ] NFR Design — **EXECUTE**
  - **Rationale**: Translating the NFRs into concrete patterns: culling path, validation gates, generator design, CI seed logging and dependency scanning.
- [ ] Infrastructure Design — **SKIP**
  - **Rationale**: Local desktop binary; no cloud resources, deployment topology, networking or IaC. Nothing to map.
- [ ] Code Generation — **EXECUTE (ALWAYS)**
  - **Rationale**: Implementation of the domain, presentation, adapter and test changes.
- [ ] Build and Test — **EXECUTE (ALWAYS)**
  - **Rationale**: Build, lint, unit/UI/property test execution and verification instructions.

### OPERATIONS PHASE

- [ ] Operations — **PLACEHOLDER**
  - **Rationale**: Not executed; reserved for future deployment and monitoring workflows.

### FINAL STAGE (WORKFLOW EXTENSION)

- [ ] Archive and Reset — **EXECUTE**
  - **Rationale**: The Business Services archive extension archives this story into `aidlc-docs/archive/line-creation/` and resets `aidlc-docs/` for the next workflow, after Build and Test completes and the user approves.

---

## Module Change Sequence (Brownfield)

| Order | Module / Area | Reason | Depends On |
|---|---|---|---|
| 1 | `core::document`, `core::format`, `core::command` | Identity, entity, schema and command must exist before anything consumes them | — |
| 2 | `application::drawing`, `application::load`, `application::save` | Use cases exercise the new model and migration | 1 |
| 3 | `presentation::canvas` | Click semantics and pending-selection state | 1 |
| 4 | `adapters::config`, `adapters::ui` | Painting, input handling, configuration parsing | 1, 3 |
| 5 | `tests/ui_kittest`, CI workflow | End-to-end scenarios and quality gates | 2, 3, 4 |

**Update Approach**: Sequential with a single critical path. `core` is the coordination point; UI work cannot be validated before the model compiles, and UI tests cannot run before the adapter wiring exists.

---

## Estimated Timeline

- **Stages to execute**: 9 (Application Design, Units Generation, Functional Design, NFR Requirements, NFR Design, Code Generation, Build and Test, Archive and Reset, plus this plan)
- **Estimated Duration**: One implementation iteration — roughly 2 to 3 working days including tests and review

---

## Success Criteria

- **Primary Goal**: Amine can draw, chain, undo and persist lines between points with exact snapping, and older drawings still open.
- **Key Deliverables**:
  - Stable point identity and line entity in `core`
  - `DocumentData` version 2 with working version 1 migration
  - Line tool with preview, chaining, cancellation, same-point rejection
  - Configurable 1 px default stroke via `GraphicsConfig` and `config/samcad.env`
  - Unit, `egui_kittest` and `proptest` coverage for all seven stories
- **Quality Gates**:
  - `cargo fmt --all --check`, `cargo clippy --all-targets --locked -- -D warnings`, `cargo build --locked --all-targets`, `cargo test --locked`
  - Existing 80% coverage gate still met
  - Version 1 fixture opens unchanged; version 2 round-trip is lossless
  - Dependency vulnerability scan present in CI (SECURITY-10) with seeds logged for property tests (PBT-08)
- **Integration Testing**: All layers exercised through the headless UI suite, not just isolated unit tests.
