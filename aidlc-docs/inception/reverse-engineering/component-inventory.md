# Component Inventory

## Application Packages

| Package / Module | Purpose |
|---|---|
| `samcad` (Cargo package) | Single binary + library crate; the whole application. |
| `core` | Domain model, commands, ports, file schema, machine metadata. |
| `application` | Use cases: drawing, tool, window, save, load. |
| `presentation` | egui-agnostic camera, click semantics, snapping, view models. |
| `adapters` | egui UI, zenity file dialogs, window bridge, configuration. |
| `main.rs` | Composition root; launches the native window. |

## Infrastructure Packages

None. The application has no CDK, Terraform, CloudFormation, container, or deployment package. It runs as a local desktop binary.

## Shared Packages

| Module | Kind | Purpose |
|---|---|---|
| `core::document` | Model | `Point`, `Document` entities and serialization conversion. |
| `core::command` | Utility / model | Undo/redo command trait and history. |
| `core::model` | Model | `Tool` enumeration. |
| `core::ports` | Interface | Driving/driven port traits. |
| `core::format` | Model | `.samcad` JSON schema and version constants. |
| `core::machine` | Utility | Hostname/IP metadata capture. |
| `presentation::component` | Shared UI model | Icon IDs, menu actions/items, window buttons, component enum. |
| `presentation::dialog` | Shared UI model | Generic dialog model, buttons, open/closed state. |
| `adapters::util::env_parser` | Utility | `KEY=VALUE` and RGBA parsing. |
| `adapters::config` | Utility | Typed configuration loaded from `config/samcad.env`. |

## Test Packages

| Test target | Kind | Purpose |
|---|---|---|
| Inline `#[cfg(test)]` modules in `src/**` | Unit tests | Domain, controllers, presentation, adapters. |
| `tests/ui_kittest.rs` + `tests/ui_kittest/` | End-to-end UI tests | Headless widget-tree tests for canvas, palette, bars, dialogs, keyboard, file operations. |
| `scripts/coverage_gate.py` | CI utility | Enforces the 80% production-line coverage gate from lcov. |

## Total Count

- **Total Packages**: 1 Cargo crate (plus 1 integration-test target)
- **Application Modules**: 4 layers + composition root
- **Infrastructure**: 0
- **Shared Modules**: 10
- **Test Targets**: 2 (unit + integration/e2e)
- **Source Files**: 38 Rust files under `src/` (≈5,150 lines)
- **Test Files**: 8 Rust files under `tests/`
- **Test Functions**: 137 (`#[test]` occurrences across `src/` and `tests/`)
- **Assets**: 5 SVG icons, 1 embedded RGBA cursor, 1 PNG source image
