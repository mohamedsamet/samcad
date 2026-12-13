# Dependencies

## Internal Dependencies

```mermaid
flowchart TD
    MAIN["main.rs"]
    UI["adapters/ui"]
    WINADP["adapters/window"]
    CFG["adapters/config"]
    UTIL["adapters/util"]
    PRES["presentation"]
    APP["application"]
    CORE["core"]

    MAIN --> UI
    MAIN --> WINADP
    MAIN --> APP

    UI --> PRES
    UI --> APP
    UI --> CORE
    UI --> CFG
    UI --> UTIL
    CFG --> UTIL

    PRES --> CORE
    APP --> CORE
    APP --> PRES
    WINADP --> CORE
```

### `main` depends on `adapters`, `application`
- **Type**: Compile.
- **Reason**: composition root constructs concrete controllers/adapters and launches the UI.

### `adapters/ui` depends on `presentation`
- **Type**: Compile.
- **Reason**: renders view models/components and uses camera/click/snap logic.

### `adapters/ui` depends on `application`
- **Type**: Compile.
- **Reason**: instantiates `SaveController` and `LoadController` and calls their use cases.

### `adapters/ui` depends on `core`
- **Type**: Compile.
- **Reason**: calls driving ports (`WindowUseCase`, `ToolUseCase`, `DrawingUseCase`) and uses `Point`.

### `adapters/ui` depends on `adapters/config`
- **Type**: Compile.
- **Reason**: reads graphics configuration once at startup.

### `adapters/config` depends on `adapters/util`
- **Type**: Compile.
- **Reason**: parses `config/samcad.env` through `env_parser`.

### `presentation` depends on `core`
- **Type**: Compile.
- **Reason**: uses `Point`, `Tool`, `Document`, and `DrawingUseCase`.

### `application` depends on `core`
- **Type**: Compile.
- **Reason**: implements ports and manipulates domain entities.

### `application` depends on `presentation`
- **Type**: Compile.
- **Reason**: save/load serialize and restore `presentation::canvas::Camera`. This is the one inward-pointing exception to the stated layering (presentation is not a lower layer than application); it exists because `Camera` is treated as shared state rather than a pure UI concept.

### `adapters/window` depends on `core`
- **Type**: Compile.
- **Reason**: implements the `WindowActions` driven port.

## External Dependencies

### `eframe`
- **Version**: 0.37
- **Purpose**: native window, event loop, viewport commands, re-exports `egui`.
- **License**: MIT OR Apache-2.0

### `egui_extras`
- **Version**: 0.37 (`svg` feature)
- **Purpose**: image loaders and SVG rasterization for palette icons.
- **License**: MIT OR Apache-2.0

### `serde`
- **Version**: 1.0 (`derive`)
- **Purpose**: derive serialization for the `.samcad` schema.
- **License**: MIT OR Apache-2.0

### `serde_json`
- **Version**: 1.0
- **Purpose**: JSON reading/writing (pretty-printed files).
- **License**: MIT OR Apache-2.0

### `gethostname`
- **Version**: 0.4
- **Purpose**: hostname for `MachineInfo`.
- **License**: MIT

### `local-ip-address`
- **Version**: 0.3
- **Purpose**: primary IPv4 address for `MachineInfo`.
- **License**: MIT OR Apache-2.0

### `time`
- **Version**: 0.3 (`formatting`)
- **Purpose**: RFC 3339 `saved_at` timestamp.
- **License**: MIT OR Apache-2.0

### `thiserror`
- **Version**: 1.0
- **Purpose**: `LoadError` / `SaveError` derives.
- **License**: MIT OR Apache-2.0

### `egui_kittest` (dev)
- **Version**: 0.37 (`eframe`)
- **Purpose**: headless widget-tree e2e tests.
- **License**: MIT OR Apache-2.0

### `tempfile` (dev)
- **Version**: 3
- **Purpose**: temporary files/directories in tests.
- **License**: MIT OR Apache-2.0

### System dependency: `zenity`
- **Version**: distribution-provided
- **Purpose**: native save/open dialogs on Linux.
- **License**: LGPL-2.1 (system package; not linked, invoked as a process)

> Transitive dependency versions are resolved in `Cargo.lock`. The repository commits `Cargo.lock`, and CI builds with `--locked`.
