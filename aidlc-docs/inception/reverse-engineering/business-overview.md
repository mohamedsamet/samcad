# Business Overview

## Business Context Diagram

```mermaid
flowchart LR
    USER["User (draughtsman)"]
    SAMCAD["SamCAD desktop application"]
    FS["Local file system"]
    OS["Desktop / window manager"]

    USER -->|"selects tools, clicks canvas, zooms, pans"| SAMCAD
    SAMCAD -->|"renders drawing and status"| USER
    SAMCAD -->|"reads and writes .samcad JSON files"| FS
    SAMCAD -->|"minimize / close commands"| OS
    SAMCAD -->|"native save/open dialogs via zenity"| OS
```

## Business Description

- **Business Description**: SamCAD is a lightweight 2D CAD desktop application. It gives the user an infinite drawing canvas, a palette of drawing tools, and a native file format so drawings survive between sessions. The product is currently at an early stage: the Point tool is fully functional, the remaining tools (Line, Circle, Rectangle, Arc) are selectable but do not create geometry yet. The application is a single-user, local, offline desktop tool — there is no server, account, network API, or database.

- **Business Transactions**:

| ID | Transaction | Description |
|---|---|---|
| BT-01 | Create point | With the Point tool active, a primary click places a point marker at the clicked world coordinate (or at the snapped coordinate when near an existing point). |
| BT-02 | Select tool | The user selects one of Point, Line, Circle, Rectangle, Arc from the left palette; exactly one may be active; Esc clears the selection. |
| BT-03 | Navigate drawing | Mouse wheel zooms around the cursor (0.01–10,000 px per world unit); middle-drag pans; primary-drag pans when no tool is active. |
| BT-04 | Snap to existing point | While the cursor is within 10 screen px of an existing point, the cursor locks onto that point, shows an indicator, and uses its exact coordinates for the next click. |
| BT-05 | Start new project | File > New Project clears the drawing, camera, path, and undo history; if the drawing is dirty the user is first asked to save or discard. |
| BT-06 | Save drawing | File > Save / Save As serializes the document, camera, timestamp, and machine info to a `.samcad` JSON file; the window title marks unsaved changes with `*`. |
| BT-07 | Open drawing | File > Open Project loads a `.samcad` file and restores the document and camera; unsaved work triggers a save/discard/cancel choice. |
| BT-08 | Undo / redo | Ctrl+Z and Ctrl+Y / Ctrl+Shift+Z walk the command history; loading a file establishes a new baseline with empty history. |
| BT-09 | Window control | The always-visible main bar offers minimize and close through the window adapter. |
| BT-10 | Export | The Export menu entry exists but currently performs no action (placeholder). |

- **Business Dictionary**:

| Term | Meaning |
|---|---|
| **World coordinates** | Unbounded drawing coordinates stored as `f64`, Y-up (CAD/DXF convention). |
| **Canvas / screen coordinates** | egui-local screen points (`f32`), origin at the canvas top-left, Y-down. |
| **Camera** | The mapping between world and screen coordinates: an origin plus a zoom factor. |
| **Point** | A zero-dimensional drawing entity rendered as a filled circle. |
| **Document** | The in-memory collection of drawing entities; today only points. |
| **Tool** | The active drawing mode selected in the palette. |
| **Snap target** | An existing entity position the cursor locks onto within the snap radius. |
| **Undo history / command** | A stack of reversible document mutations. |
| **Dirty** | The document differs from the last saved baseline. |
| **`.samcad`** | Native versioned JSON file (document + camera + metadata). |
| **Baseline (saved points)** | Snapshot of the point list used to compute the dirty flag. |

## Component Level Business Descriptions

### `core` (domain)
- **Purpose**: Defines what a drawing is and what operations are allowed, independent of any UI or I/O.
- **Responsibilities**: Point and Document entities, command/undo history, tool enumeration, port traits, native file schema, machine metadata.

### `application` (use cases)
- **Purpose**: Implements the business transactions that the UI can invoke.
- **Responsibilities**: Maintain the document, selection, undo history, dirty state, and current file path; perform save/load; forward window commands.

### `presentation` (product decisions)
- **Purpose**: Expresses what the user sees and what a click means without depending on egui.
- **Responsibilities**: Camera math, click-to-action mapping, snap-target search, palette/main-bar/dialog view models.

### `adapters` (frameworks)
- **Purpose**: Connect the domain to the real world: egui/eframe rendering, zenity file dialogs, environment configuration, window commands.
- **Responsibilities**: Paint frames, translate input events, call use-case ports, drive the OS window and file dialogs.

### `main.rs` (composition root)
- **Purpose**: Wire concrete adapters to use cases and launch the native window.
- **Responsibilities**: Construct controllers and adapters, call `eframe::run_native`. No business logic.

### `tests/ui_kittest` (end-to-end UI tests)
- **Purpose**: Verify user-visible behaviour through the real widget tree.
- **Responsibilities**: Simulate clicks, keys, and file operations against `SamcadApp` headlessly.
