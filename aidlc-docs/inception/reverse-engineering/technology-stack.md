# Technology Stack

## Programming Languages

| Language | Version | Usage |
|---|---|---|
| Rust | 2024 edition (requires ≥ 1.85; README notes 1.100.0 on the current machine) | All application and test code. |
| Python | 3 | `scripts/coverage_gate.py` (coverage gate only). |
| Bash / shell | — | `cargo make` tasks, CI steps, `zenity` invocation. |
| JSON | — | Native `.samcad` file format. |
| SVG | — | Tool palette icons. |

## Frameworks

| Framework | Version | Purpose |
|---|---|---|
| `eframe` | 0.37 | Native window, application loop, viewport commands. |
| `egui` (via eframe) | 0.37 | Immediate-mode UI, painter, input, modal dialogs. |
| `egui_extras` | 0.37 (`svg`) | SVG image loaders and rasterization for icons. |
| `serde` / `serde_json` | 1.0 | Serialization of the native file format. |
| `thiserror` | 1.0 | Ergonomic error enums. |
| `time` | 0.3 (`formatting`) | RFC 3339 timestamps. |
| `gethostname` | 0.4 | Machine hostname metadata. |
| `local-ip-address` | 0.3 | Primary IPv4 metadata. |

## Infrastructure

| Service | Purpose |
|---|---|
| Local file system | Stores `.samcad` drawings; configuration at `config/samcad.env`. |
| Linux desktop (X11/Wayland + OpenGL) | Window, input, rendering. |
| `zenity` binary | Native save/open file dialogs. |
| GitHub Actions | CI: build, test, clippy, coverage, e2e. |

No cloud services, containers, databases, message brokers, or network APIs are used.

## Build Tools

| Tool | Version | Purpose |
|---|---|---|
| Cargo | stable | Compile, test, dependency management. |
| `rustfmt` | stable component | Formatting (`cargo fmt --all --check`). |
| `clippy` | stable component | Lints with `-D warnings`. |
| `cargo-make` | CI-installed | Task runner (`Makefile.toml`: `full`, `ci`, `cov`, `e2e`). |
| `cargo-llvm-cov` | CI-installed | Coverage measurement (lcov output). |
| Python 3 | system | Coverage threshold script. |
| `Actions`: `actions/checkout@v5`, `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2`, `taiki-e/install-action` | pinned in workflow | CI plumbing. |

## Testing Tools

| Tool | Version | Purpose |
|---|---|---|
| Rust built-in test harness | stable | Unit and integration tests. |
| `egui_kittest` | 0.37 (`eframe`) | Headless AccessKit-driven widget-tree e2e tests. |
| `tempfile` | 3 | Temporary directories/files in tests. |
| `cargo-llvm-cov` + `scripts/coverage_gate.py` | CI | 80% production-line coverage gate (inline test modules excluded). |

## Runtime Targets

| Target | Notes |
|---|---|
| Linux desktop | The only supported target; README states build/test on Linux only. |
| `samcad` binary | Frameless fullscreen window, app id `com.samcad.app`. |
