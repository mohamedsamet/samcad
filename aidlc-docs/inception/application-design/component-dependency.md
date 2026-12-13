# Component Dependencies — Line Creation

**Stage**: Application Design
**Principle preserved**: dependencies point inward only (`adapters` → `application`/`presentation` → `core`). No dependency is added from `core` to any outer layer.

---

## Dependency Matrix

`→` means "depends on at compile time". An empty cell means no dependency.

| Component | core::document | core::format | core::command | core::ports | presentation | application | adapters | egui |
|---|---|---|---|---|---|---|---|---|
| core::document | — | → (`DocumentData`, `PointData`) | | | | | | |
| core::format | | — | | | | | | |
| core::command | → | | — | | | | | |
| core::ports | → | | | — | | | | |
| presentation::canvas | → | | | → (`DrawingUseCase`) | — | | | |
| application::drawing | → | | → | → | → (`Camera`) | — | | |
| application::load | → | → | | | → (`Camera`) | — | | |
| application::save | → | → | | | → (`Camera`) | — | | |
| adapters::ui::canvas | → | | | | → | | | → |
| adapters::ui::app | → | | | → | → | → | → | → |
| adapters::config | | | | | | | | → |
| tests::ui_kittest | → | | | → | → | → | → | → |

New edges introduced by this feature:

| Edge | Reason | Direction check |
|---|---|---|
| `presentation::canvas` → `core::ports` | `for_each_point`/`point_coords` already used by snapping; retained | Inward, unchanged |
| `adapters::ui::app` → `presentation::canvas::LineDraft` | Adapter owns the draft value | Outward-to-inward, correct |
| `application::load` → `core::format::DocumentDataError` | Typed validation errors | Inward, correct |

No edge points from `core` to `presentation`, `application`, `adapters`, `egui`, configuration or the filesystem.

---

## Dependency Graph

```mermaid
graph TD
    subgraph CORE["core"]
        DOC["document<br/>Point, Coords, Line, Document"]
        FMT["format<br/>DocumentData v2, validation"]
        CMD["command<br/>AddPointCommand, AddLineCommand"]
        PORTS["ports<br/>DrawingUseCase"]
    end

    subgraph PRES["presentation"]
        PCAN["canvas<br/>LineDraft, CanvasAction, snap"]
    end

    subgraph APP["application"]
        DRAW["drawing<br/>DrawingController"]
        LOAD["load<br/>LoadController"]
        SAVE["save<br/>SaveController"]
    end

    subgraph ADAPT["adapters"]
        AUC["ui::canvas<br/>painting, culling"]
        AUA["ui::app<br/>SamcadApp"]
        CFG["config<br/>GraphicsConfig"]
    end

    subgraph TEST["tests"]
        KIT["ui_kittest"]
        PROPT["proptest suite"]
    end

    DOC --> FMT
    CMD --> DOC
    PORTS --> DOC
    PCAN --> DOC
    PCAN --> PORTS
    DRAW --> DOC
    DRAW --> CMD
    DRAW --> PORTS
    DRAW --> PCAN
    LOAD --> DOC
    LOAD --> FMT
    LOAD --> PCAN
    SAVE --> DOC
    SAVE --> FMT
    SAVE --> PCAN
    AUC --> PCAN
    AUC --> CFG
    AUA --> AUC
    AUA --> PCAN
    AUA --> DRAW
    AUA --> LOAD
    AUA --> SAVE
    AUA --> CFG
    KIT --> AUA
    PROPT --> DOC
    PROPT --> CMD

    style DOC fill:#4CAF50,stroke:#1B5E20,stroke-width:2px,color:#fff
    style FMT fill:#4CAF50,stroke:#1B5E20,stroke-width:2px,color:#fff
    style CMD fill:#4CAF50,stroke:#1B5E20,stroke-width:2px,color:#fff
    style PORTS fill:#4CAF50,stroke:#1B5E20,stroke-width:2px,color:#fff
    style PCAN fill:#FFA726,stroke:#E65100,stroke-width:2px,color:#000
    style DRAW fill:#42A5F5,stroke:#0D47A1,stroke-width:2px,color:#000
    style LOAD fill:#42A5F5,stroke:#0D47A1,stroke-width:2px,color:#000
    style SAVE fill:#42A5F5,stroke:#0D47A1,stroke-width:2px,color:#000
    style AUC fill:#AB47BC,stroke:#4A148C,stroke-width:2px,color:#fff
    style AUA fill:#AB47BC,stroke:#4A148C,stroke-width:2px,color:#fff
    style CFG fill:#AB47BC,stroke:#4A148C,stroke-width:2px,color:#fff
    style KIT fill:#BDBDBD,stroke:#424242,stroke-width:2px,color:#000
    style PROPT fill:#BDBDBD,stroke:#424242,stroke-width:2px,color:#000
```

### Text Alternative

```text
core::format  <-- core::document <-- core::command
                        ^
                        |-- core::ports <-- presentation::canvas
                        |                       ^
                        |-- application::drawing + application::load/save
                        |                       ^
                        +-- adapters::ui::canvas -> adapters::ui::app
                                                -> adapters::config
tests::ui_kittest -> adapters::ui::app
tests::proptest  -> core::document + core::command
```

---

## Communication Patterns

| From | To | Pattern | Payload |
|---|---|---|---|
| `SamcadApp` | `presentation::canvas` | Direct function call | Pointer position, camera, draft state |
| `SamcadApp` | `DrawingController` | Port trait call (`DrawingUseCase`) | `Coords`, `PointId`, `LineId` |
| `DrawingController` | `Document` | Direct mutation inside a command | Entities and identifiers |
| `LoadController` | `core::format` | Function call | `DocumentData`, `DocumentDataError` |
| `adapters::ui::canvas` | `DrawingUseCase` | Read-only iteration | Points and lines via callbacks |
| `adapters::ui::canvas` | `GraphicsConfig` | Immutable borrow | Colours and widths |

No asynchronous messaging, channels or event bus is introduced. The application is single-threaded and frame-driven, as today.

---

## Data Flow — Click to Committed Line

```mermaid
sequenceDiagram
    actor User
    participant App as SamcadApp
    participant Canvas as ui::canvas
    participant Pres as presentation::canvas
    participant Draw as DrawingController
    participant Doc as Document
    participant Hist as CommandHistory

    User->>Canvas: primary click
    Canvas->>Pres: find_snap_target(drawing, camera, cursor, 10px)
    Pres-->>Canvas: Option<SnapTarget { id, coords }>
    Canvas->>Pres: click_action(tool, draft, snapped, world)
    Pres-->>Canvas: BeginLine / CreateAndBeginLine / CompleteLine / None
    Canvas->>App: action
    alt point must be created
        App->>Draw: add_point(coords)
        Draw->>Hist: execute(AddPointCommand)
        Hist->>Doc: add_point -> PointId
        Doc-->>App: PointId
    end
    alt completing a line
        App->>Draw: add_line(start, end)
        Draw->>Hist: execute(AddLineCommand)
        Hist->>Doc: add_line -> LineId
        App->>App: draft.complete_with(end)
    end
    App->>Canvas: next frame paints lines and preview
```

## Data Flow — Save and Open

```mermaid
sequenceDiagram
    actor User
    participant App as SamcadApp
    participant Save as SaveController
    participant Load as LoadController
    participant Fmt as core::format
    participant Doc as Document
    participant FS as FileSystem

    User->>App: save
    App->>Save: save_as(path, drawing, camera)
    Save->>Doc: to_data()
    Doc-->>Save: DocumentData v2 (counters, points, lines)
    Save->>FS: write JSON envelope
    App->>App: mark_saved()

    User->>App: open
    App->>Load: load(path)
    Load->>FS: read
    Load->>Fmt: validate() or migrate_v1() + validate()
    alt invalid
        Fmt-->>Load: DocumentDataError
        Load-->>App: LoadError::InvalidDocument
    else valid
        Load->>Doc: from_data()
        Load-->>App: LoadResult { document, camera }
        App->>App: replace_document + clear history
    end
```

---

## Coupling and Cohesion Assessment

| Component | Coupling introduced | Cohesion note |
|---|---|---|
| `core::document` | Depends only on `core::format` data types | High: one aggregate owns all identity and geometry invariants |
| `presentation::canvas` | Gains `LineDraft` and richer action enum | High: all click semantics in one pure module |
| `application::drawing` | No new external dependency | High: one controller owns document, history, baseline |
| `application::load` | Gains `DocumentDataError` | High: single load pipeline with explicit validation stage |
| `adapters::ui::app` | Owns one more state value (draft) | Acceptable: UI state belongs in the UI adapter |

---

## Boundary Verification Checklist

- [x] `core` imports no `egui`, no `adapters`, no filesystem access
- [x] `presentation` imports only `core`
- [x] `application` imports `core` and `presentation::Camera` only
- [x] `adapters` imports all inner layers and `egui`
- [x] `tests` may import any layer
- [x] No circular module dependency is introduced
- [x] Composition root (`main.rs`) remains the only place where concrete adapters are constructed
