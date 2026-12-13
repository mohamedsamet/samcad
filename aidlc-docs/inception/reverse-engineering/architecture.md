# System Architecture

## System Overview

SamCAD is a single-binary Rust desktop application built on `eframe`/`egui` and organised as a hexagonal (ports and adapters) architecture inside one Cargo crate. Dependencies point inwards only:

- `core` depends on no UI framework, filesystem, or network crate.
- `application` and `presentation` depend on `core`.
- `adapters` depend on `core`, `presentation`, and the application use cases.
- `main.rs` is the composition root that wires everything together.

The application is local and offline: no services, no database, no remote APIs. The only external integration points are the local file system, the Linux desktop window manager, and the `zenity` binary used for native file dialogs.

## Architecture Diagram

```mermaid
flowchart TD
    subgraph ENTRY["Composition root"]
        MAIN["src/main.rs"]
    end

    subgraph ADAPTERS["adapters (frameworks)"]
        UI["ui: SamcadApp, main_bar, tool_panel, canvas, dialog, theme"]
        FILEDLG["ui/file_dialog: zenity adapter"]
        WINADP["window: channel + viewport bridge"]
        CFG["config + util: config/samcad.env parser"]
    end

    subgraph PRES["presentation (egui-agnostic)"]
        PCAM["canvas: Camera, click_action, snapping"]
        PMODELS["palette, component, main_bar, dialog, new_project, open_project"]
    end

    subgraph APP["application (use cases)"]
        DRAW["DrawingController"]
        TOOL["ToolController"]
        WINC["WindowController"]
        SAVE["SaveController"]
        LOAD["LoadController"]
    end

    subgraph CORE["core (domain)"]
        PORTS["ports: WindowUseCase, ToolUseCase, DrawingUseCase, WindowActions"]
        DOC["document: Point, Document"]
        CMD["command: Command, CommandHistory"]
        MODEL["model: Tool"]
        FMT["format: SamcadFile, DocumentData"]
        MACH["machine: hostname + IP"]
    end

    MAIN --> DRAW
    MAIN --> TOOL
    MAIN --> WINC
    MAIN --> UI
    MAIN --> WINADP

    UI -->|"calls driving ports"| PORTS
    UI -->|"reads view models"| PMODELS
    UI --> CFG
    UI --> FILEDLG
    UI -->|"SaveController / LoadController"| SAVE
    UI --> LOAD
    UI -->|"paints"| PCAM

    DRAW -.->|"implements"| PORTS
    TOOL -.->|"implements"| PORTS
    WINC -.->|"implements"| PORTS
    WINC -->|"calls driven port"| PORTS
    WINADP -.->|"implements"| PORTS

    APP --> CORE
    PRES --> CORE
    ADAPTERS --> CORE
    ADAPTERS --> PRES
```

## Component Descriptions

### `core`
- **Purpose**: Innermost domain layer.
- **Responsibilities**: Entities (`Point`, `Document`), undo/redo (`Command`, `CommandHistory`, `AddPointCommand`), tool enumeration, port traits, `.samcad` data schema, machine metadata collection.
- **Dependencies**: `serde`, `thiserror`, `gethostname`, `local-ip-address` (machine info only).
- **Type**: Model / domain library.

### `application`
- **Purpose**: Use cases implementing the driving ports.
- **Responsibilities**: `DrawingController` (document, commands, dirty baseline), `ToolController` (active tool), `WindowController` (forwards window commands), `SaveController` (serialize and write), `LoadController` (read, validate, deserialize, migrate legacy-format guard).
- **Dependencies**: `core`, `presentation::canvas::Camera`, `serde_json`, `time`.
- **Type**: Application service layer.

### `presentation`
- **Purpose**: UI/product decisions with no egui dependency.
- **Responsibilities**: Camera and coordinate transforms, click semantics, snap-target search, palette components, main-bar view model, dialog models and state.
- **Dependencies**: `core` only.
- **Type**: Presentation/view-model library.

### `adapters`
- **Purpose**: Framework-specific implementations.
- **Responsibilities**: egui rendering (`SamcadApp`, bars, palette, canvas, dialogs), zenity file dialogs, window-command channel bridge, `config/samcad.env` loading and parsing, embedded cursor and SVG icons.
- **Dependencies**: `core`, `presentation`, `application`, `eframe`/`egui`, `egui_extras`.
- **Type**: Adapter layer.

### `main.rs`
- **Purpose**: Composition root.
- **Responsibilities**: Build `WindowActionAdapter` + bridge, `WindowController`, `ToolController`, `DrawingController`, inject `ZenityFileDialog`, launch `eframe::run_native`.
- **Dependencies**: all layers.
- **Type**: Binary entry point.

### `tests/ui_kittest`
- **Purpose**: Headless end-to-end UI verification through the real egui widget tree using AccessKit queries.
- **Dependencies**: `egui_kittest`, `tempfile`, the crate under test.
- **Type**: Test package.

## Data Flow

### Click-to-point flow

```mermaid
sequenceDiagram
    actor User
    participant UI as adapters/ui/canvas
    participant Pres as presentation/canvas
    participant Draw as DrawingController
    participant Hist as CommandHistory
    participant Doc as Document
    participant App as SamcadApp

    User->>App: primary click on canvas
    App->>UI: canvas::show(...)
    UI->>Pres: find_snap_target(drawing, camera, cursor, 10px)
    Pres-->>UI: Some(SnapTarget::Point) or None
    UI->>UI: cursor_world = snapped point or raw screen_to_world
    UI->>Pres: click_action(selected_tool, cursor_world)
    Pres-->>UI: Some(AddPoint(point)) only for Tool::Point
    UI->>Draw: add_point(point)
    Draw->>Hist: execute(AddPointCommand, document)
    Hist->>Doc: add_point(point)
    UI->>Doc: paint via for_each_point (culled)
```

### Save flow

```mermaid
sequenceDiagram
    actor User
    participant App as SamcadApp
    participant Dlg as FileDialog (zenity)
    participant Save as SaveController
    participant Draw as DrawingController
    participant Mach as core/machine
    participant FS as Local file system

    User->>App: File > Save / Ctrl+S
    alt no current path
        App->>Dlg: save_dialog("untitled.samcad")
        Dlg-->>App: Some(path) or None
    end
    App->>Save: save_as(path, drawing, camera)
    Save->>Draw: for_each_point(...)
    Save->>Mach: collect_machine_info()
    Save->>Save: build SamcadFile + serde_json
    Save->>FS: write(path, json)
    App->>Draw: mark_saved()
```

### Open flow

```mermaid
sequenceDiagram
    actor User
    participant App as SamcadApp
    participant Dlg as FileDialog (zenity)
    participant Load as LoadController
    participant FS as Local file system
    participant Draw as DrawingController

    User->>App: File > Open / Ctrl+O
    App->>Dlg: open_dialog()
    Dlg-->>App: Some(path)
    alt drawing dirty
        App->>User: Save / Don't Save / Cancel dialog
    end
    App->>Load: load(path)
    Load->>FS: read_to_string(path)
    Load->>Load: reject legacy encrypted blob, parse JSON, check version
    Load-->>App: LoadResult { document, camera }
    App->>Draw: replace_document(document)
    App->>App: camera = result.camera, current_path = path
```

## Integration Points

- **External APIs**: None. The application makes no network calls.
- **Databases**: None. Drawings are plain JSON files.
- **Third-party services**: `zenity` (system binary) for native save/open dialogs on Linux; the desktop window manager for minimize/close.
- **File format**: `.samcad` versioned JSON (`SamcadFile { samcad_version, saved_at, machine, document, camera }`).

## Infrastructure Components

- **CDK stacks**: None.
- **Deployment model**: Local desktop binary; build with Cargo, distribute the executable. Requires a Linux desktop with OpenGL (X11 or Wayland).
- **Networking**: None.
- **CI/CD**: GitHub Actions workflow `.github/workflows/ci.yml` runs formatting, clippy, build, tests, coverage gate (80%), and the kittest end-to-end suite.
