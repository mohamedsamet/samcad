# Requirements — Line Creation Between Two Existing Points

**Project**: SamCAD (brownfield)
**Requirement source**: `docs/line-creation/requirements.md` — "add the functionality to draw a line from and existing two point"
**Generated**: 2026-12-13T17:47:48Z
**Depth**: Standard (adaptive)

---

## 1. Intent Analysis

| Aspect | Assessment |
|---|---|
| Request clarity | Clear — a specific, well-defined editor capability |
| Request type | New Feature (activates the existing `Tool::Line` placeholder) |
| Initial scope estimate | Multiple components in one crate: `core`, `presentation`, `application`, `adapters`, plus tests |
| Complexity estimate | Moderate — small user-facing behaviour, but it introduces stable point identity, a new entity, a file-schema migration and undo granularity changes |

The reverse-engineering analysis confirms the codebase already anticipates this feature: `Tool::Line` exists in the toolbar, `Document` is documented as "points only for now", and the `.samcad` format is explicitly versioned for migration. The work is therefore an extension of existing seams, not new architecture.

---

## 2. Functional Requirements

### FR-1 — Line tool activation
Selecting the Line tool in the toolbar arms line creation. Today `Tool::Line` is selectable but `presentation::canvas::click_action` returns `None` for it. After this change, primary clicks on the canvas produce line-creation actions while the tool is active.

### FR-2 — First endpoint selection
On the first primary click with the Line tool active:
- If an existing point is within the existing snap radius (10 screen px), that point is used as the first endpoint. The existing snap behaviour (`find_snap_target`, `SNAP_RADIUS_PX`) is reused unchanged.
- If no existing point is within the snap radius, a new point marker is created at the clicked world position (per answer Q3 = C) and used as the first endpoint.

### FR-3 — Second endpoint selection
The second primary click selects the second endpoint using the same rules as FR-2 (snap to an existing point when within 10 px, otherwise create a new point). Points must be distinct: a second click that resolves to the same point as the first endpoint must not create a zero-length line. The pending selection is cancelled or ignored and the first endpoint remains selected.

### FR-4 — Live rubber-band preview
Between the first and second click, a rubber-band line is drawn from the first endpoint to the current cursor position, following the pointer. The preview uses the same stroke configuration as committed lines (NFR/styling requirement FR-10) and does not persist.

### FR-5 — Chained creation
When a line is committed, the Line tool stays active and the line's second endpoint becomes the start of the next line (per answer Q8 = C). A subsequent click creates the next line from that shared point. Chaining can be broken explicitly by pressing `Esc` (clears the pending start point and preview) or by selecting a different tool.

### FR-6 — Stable point identity
Points receive a stable, document-unique identifier that survives insertion, removal and reordering (per answer Q4 = C). Lines reference their endpoints by that identity, never by `Vec` index. Equality and dirty-state tracking in `Document` must account for identifiers, lines and their order.

### FR-7 — Line entity and endpoint fallback
A line is a distinct entity with its own identifier, two endpoint references and a cached copy of the endpoint world coordinates captured at creation time (per answer Q10 = B). While the referenced points exist, rendering uses their live coordinates; if a referenced point no longer exists, the line renders using its cached coordinates. Deleting points or lines is not implemented in this iteration (see §7).

### FR-8 — Persistence and migration
Lines and point identifiers are persisted in `.samcad` files (per answer Q5 = A):
- `DocumentData::CURRENT_VERSION` becomes `2`.
- Version 2 records points with identifiers and a `lines` collection with line identifiers, endpoint references and cached coordinates.
- Version 1 documents still load: points are assigned fresh identifiers on load, the line list is empty, and the drawing renders exactly as before.
- Saving any open drawing writes version 2. The top-level `SamcadFile::CURRENT_VERSION` stays at `1`, because the file envelope is unchanged and the document schema carries its own version.
- No other version of `DocumentData` is silently accepted.

### FR-9 — Undo/redo granularity
Every mutation is a command (per answer Q6 = B):
- Committing a line is one `Command` whose undo removes exactly that line and whose redo restores it.
- Point markers created as endpoints are separate `AddPointCommand`s already in the history.
- Consequence: the first Undo removes the line, the second removes the second endpoint (if it was newly created), the third removes the first endpoint (if it was newly created). Points that were snapped-to were never created and are not undone.
- Redo replays the same order and restores identical identifiers, so redo after undo produces a document equal to the pre-undo document.

### FR-10 — Rendering and styling configuration
Lines are rendered as straight strokes between their endpoints, with colour and width configurable through `GraphicsConfig` (per answer Q9 = C, width 1 px):
- New `GraphicsConfig` fields for line colour and line width, defaulting to white and `1.0`.
- New `config/samcad.env` keys (for example `LINE_COLOR` and `LINE_WIDTH`) parsed by the existing env parser, falling back to defaults on missing/malformed values, consistent with the existing `POINT_COLOR`/`POINT_RADIUS` behaviour.
- Line drawing uses the same world-to-screen camera transform and the same culling approach as point rendering.

### FR-11 — Dirty flag and save lifecycle
Creating a line marks the drawing dirty; saving clears the dirty flag; loading a file establishes a clean baseline that includes lines. `DrawingController`'s saved baseline must cover the full document content, not only the point list.

---

## 3. Data and Format Requirements

### DM-1 — Point identity
`Document` assigns a document-scoped, monotonically increasing identifier to each point. Identifiers are not reused within a document. Identifier allocation itself is not undoable state (consistent with existing behaviour where command bookkeeping is not part of the document).

### DM-2 — Line entity
`Document` stores lines independently from points. A line holds: its own identifier, the two endpoint point-identifiers, and the cached start/end world coordinates. Order of insertion is preserved for deterministic serialization and equality.

### DM-3 — Serialization schema (version 2)
`DocumentData` version 2 carries point records including identifiers and a `lines` array of line records. The schema is serialized with `serde` and remains plain JSON. Unknown fields in a version 2 document are rejected rather than silently ignored, so corrupted or future documents fail loudly.

### DM-4 — Input validation on load
Loading rejects, with a typed `LoadError` variant rather than a panic:
- non-finite coordinates (`NaN`, `±inf`) in points or cached line coordinates;
- a line whose start and end reference the same point;
- a line that references a point identifier absent from the document (when the cached coordinates are also absent).

Error messages remain user-facing and generic, consistent with the existing `LoadError` display strings.

---

## 4. Non-Functional Requirements

### NFR-1 — Performance
Line selection and rendering stay within the existing interactive budget: clicking must not scan more than the existing point set for snapping, and rendering must be culled like points so that a document with thousands of lines keeps panning and zooming responsive. The preview must not allocate a persistent structure per frame beyond a single line segment.

### NFR-2 — Usability
The snap indicator that already appears near point markers must also indicate when the cursor will snap for line endpoints. The pending-start state must be visibly obvious (rubber band plus the selected start point) and cancellable with `Esc`. The Line tool's active state remains visible in the toolbar.

### NFR-3 — Reliability
No panics on malformed, truncated, hand-edited or future-version `.samcad` files. All fallible I/O and deserialization paths return `Result` and surface typed errors. Error paths leave the previously loaded document intact.

### NFR-4 — Maintainability
Layering is preserved: entities and commands in `core` with no UI or filesystem dependency; click semantics and snapping in `presentation`; mutation orchestration in `application`; egui painting and config parsing in `adapters`. No new crate-level dependencies beyond those required for testing (see NFR-6).

### NFR-5 — Security
- Deserialization of untrusted local files uses typed `serde` structures; no dynamic or untyped deserialization and no `unsafe`.
- Malformed input is rejected with generic user-facing messages; no panic, stack trace or internal path is surfaced in the UI.
- Supply chain: `Cargo.lock` stays committed; a dependency vulnerability scan step is added to CI (see §6, SECURITY-10).
- No credentials, secrets or network calls are introduced.

### NFR-6 — Testing and verification
Per answer Q11 = B, coverage is both unit-level and end-to-end:
- Unit tests for the document model (identity, line insertion/removal, equality), commands (`AddLineCommand` execute/undo/redo), click semantics (first click, second click, same-point rejection, chaining), serialization and version 1 → 2 migration.
- `egui_kittest` UI tests driving the real widget tree: select the Line tool, click two snapped points, assert the committed line, assert the rubber-band preview state between clicks, and assert chaining.
- Property-based tests using `proptest` added as a dev-dependency, covering the properties listed in §6.
- Existing example-based tests remain; property tests complement them and never replace them (PBT-10).
- CI (`fmt`, `clippy -D warnings`, build, test, coverage gate) must pass; property tests run in CI with the failure seed logged (PBT-08).

### NFR-7 — Backward compatibility
Version 1 `.samcad` files open without user intervention and render identically. Re-saving upgrades them to version 2. No user-visible migration prompt is required.

---

## 5. Extension Compliance Summary

### Security Baseline

| Rule | Status | Rationale |
|---|---|---|
| SECURITY-01 Encryption at rest/in transit | N/A | Local JSON files only; no data store, no network transport |
| SECURITY-02 Access logging on intermediaries | N/A | No network intermediaries |
| SECURITY-03 Application-level logging | N/A | Local desktop binary; no deployed component or centralized log service. Requirement notes that load errors are surfaced through `LoadError`, not a logging pipeline |
| SECURITY-04 HTTP security headers | N/A | No HTTP endpoints |
| SECURITY-05 API input validation | N/A | No API. Equivalent local-file validation is captured in DM-4 |
| SECURITY-06 Least-privilege policies | N/A | No IAM/cloud policies |
| SECURITY-07 Network configuration | N/A | No networking |
| SECURITY-08 Application access control | N/A | Local single-user desktop app; no authentication or remote principals |
| SECURITY-09 Hardening/misconfiguration | Compliant (scoped) | No default credentials, no sample app, no directory listing; error text stays generic per NFR-5 |
| SECURITY-10 Software supply chain | Compliant at requirements level | Lockfile committed and CI builds with `--locked`; requirement adds a dependency vulnerability scan step and keeps dependencies from crates.io only. Implementation verified at Build and Test |
| SECURITY-11 Secure design principles | Compliant (scoped) | Misuse case documented: hand-crafted/corrupted `.samcad` document attempting to reference missing points or inject non-finite geometry is rejected by DM-4; rate limiting N/A |
| SECURITY-12 Authentication/credentials | N/A | No authentication |
| SECURITY-13 Software/data integrity | Compliant at requirements level | Typed serde deserialization plus DM-4 validation; no `unsafe`; CI definitions under version control |
| SECURITY-14 Alerting/monitoring | N/A | No deployed service or log retention obligation |
| SECURITY-15 Exception handling/fail-safe | Compliant at requirements level | NFR-3 requires typed errors, no panics, and preserving the current document on failure; implementation verified in tests |

### Resiliency Baseline (directional, design-time)

| Rule | Status | Rationale |
|---|---|---|
| RESILIENCY-01 Critical workload identification | Compliant (scoped) | Single local desktop workload, classified Low/Medium criticality; no upstream/downstream services |
| RESILIENCY-02 Availability/RTO/RPO | N/A | No hosted service. Local file durability is delegated to the OS/user; RTO/RPO, DR strategy, change-management, CI/CD, incident-response and resiliency-testing prompts do not apply to a local drawing feature and are not raised |
| RESILIENCY-03 Change management | N/A | Local tooling; the repository's existing PR/CI flow is used |
| RESILIENCY-04 Automated deployment/rollback | N/A | No deployment target; distribution is the repository's existing binary build |
| RESILIENCY-05 Observability | N/A | No hosted runtime |
| RESILIENCY-06 Health checks | N/A | No service |
| RESILIENCY-07 Resiliency monitoring | N/A | No hosted runtime |
| RESILIENCY-08 Multi-zone/region | N/A | No cloud topology |
| RESILIENCY-09 Auto-scaling/capacity | N/A | No servers |
| RESILIENCY-10 Dependency isolation/circuit breaking | Compliant (scoped) | All external calls in scope are local file reads/writes through the existing `FileSystem` port; they return `Result` and never block indefinitely. No remote dependencies, so circuit breakers/bulkheads are N/A |
| RESILIENCY-11 DR strategy | N/A | No production state store |
| RESILIENCY-12 Backup/replication | Compliant (scoped) | Drawing data lives in user-chosen local files; no additional backup mechanism is introduced. Users retain existing file-level backup options |
| RESILIENCY-13 Failover procedures | N/A | No failover target |
| RESILIENCY-14 Chaos/DR testing | N/A | Deferred; no resiliency mechanisms to exercise |
| RESILIENCY-15 Incident response | N/A | Local tooling; repository issue tracking is the existing process |

### Property-Based Testing (full enforcement)

| Rule | Status | Rationale |
|---|---|---|
| PBT-01 Property identification | Deferred to Functional Design | Properties enumerated below are the input to that stage |
| PBT-02 Round-trip | Compliant at requirements level | `Document` → `DocumentData` v2 → `Document` round-trip must be identity, including identifiers, line order and cached coordinates |
| PBT-03 Invariants | Compliant at requirements level | Invariants: line count preserved by round-trip; every line's endpoint identifiers resolve to existing points in a freshly built document; `Document` equality distinguishes differing line sets; adding then removing a line restores the original document |
| PBT-04 Idempotency | N/A | No operation in scope is claimed idempotent; re-running `click_action` for the same click is not meant to be idempotent |
| PBT-05 Oracle/model-based | N/A | No optimized algorithm replacing a reference implementation |
| PBT-06 Stateful | Compliant at requirements level | Undo/redo command sequences (add point, add line, chain, undo, redo) compared against a simplified model of the document |
| PBT-07 Generator quality | Compliant at requirements level | Reusable generators for `Point`, `Line`, `Document` that respect finiteness, distinct endpoints and monotonic identifiers; no raw primitive-only generators |
| PBT-08 Shrinking/reproducibility | Compliant at requirements level | `proptest` shrinking stays enabled; failing seeds are reported and CI logs them |
| PBT-09 Framework selection | Compliant at requirements level | `proptest` selected for Rust and added to `[dev-dependencies]` during Code Generation; documented here as the tech-stack decision |
| PBT-10 Complementary strategy | Compliant at requirements level | Example-based tests pin the click sequences, same-point rejection, migration and chaining; property tests cover the general invariants |

No blocking findings: every applicable rule is either compliant at requirements level (implementation verified in later stages) or explicitly N/A with rationale.

---

## 6. Traceability to Verification Answers

| Answer | Decision captured in |
|---|---|
| Q1 = B | Reverse Engineering executed (8 artifacts + metadata) |
| Q2 = C (+ snap reuse) | FR-2, FR-3, FR-4, NFR-2 |
| Q3 = C | FR-2, FR-3 |
| Q4 = C | FR-6, DM-1, DM-2 |
| Q5 = A | FR-8, DM-3, NFR-7 |
| Q6 = B | FR-9, PBT-06 |
| Q7 = A | FR-4, NFR-2 |
| Q8 = C | FR-5 |
| Q9 = C, 1 px | FR-10, NFR-4 |
| Q10 = B | FR-7, DM-2, DM-4 |
| Q11 = B | NFR-6 |
| Q12 = A | §5 Security Baseline |
| Q13 = A | §5 Resiliency Baseline |
| Q14 = A | §5 Property-Based Testing |

---

## 7. Out of Scope

- Deleting, moving, editing or selecting existing points and lines.
- Snapping to line midpoints, endpoints of other geometry, grids or ortho/polar constraints.
- Multi-segment polylines, arcs, circles, rectangles, dimensions or any other geometry.
- Line-specific styling UI (colour/width pickers); configuration is file-based only.
- Layer support, line types, z-ordering controls, hit-testing or measurement.
- Changing the top-level `.samcad` envelope version or the encrypted-legacy-file handling.

---

## 8. Assumptions and Risks

**Assumptions**
- The existing snap radius (10 px), camera transform and coordinate conventions (f64 world units, Y-up) stay unchanged.
- Point identifiers are document-local; no cross-file identity or merge semantics are required.
- `DocumentData` version 2 is the only new on-disk schema; the file envelope remains version 1.

**Risks and mitigations**
- *Identity refactor ripple*: adding identifiers changes `Point` equality and every point-list comparison (dirty flag, saved baseline, tests). Mitigation: make identity explicitly part of document equality and update the saved baseline to the whole document (FR-11).
- *Migration regressions*: version 1 files must keep rendering identically. Mitigation: example-based migration tests plus round-trip property tests (NFR-6, PBT-02).
- *Undo ordering surprises*: point creation and line creation are separate commands. Mitigation: explicit example-based tests for the three-step undo sequence described in FR-9, plus stateful PBT.
- *kittest selectors*: the headless UI test must locate points and canvas reliably after rendering changes. Mitigation: extend the existing `test_support` helpers rather than adding ad-hoc queries.

---

## 9. Summary

This iteration makes the existing Line tool functional: two snapped-or-created endpoints, a live rubber band, chained creation, stable point identity, a persisted line entity with cached-coordinate fallback, command-based undo/redo, configurable 1 px stroke rendering, backward-compatible version 2 documents, and unit + `egui_kittest` + `proptest` coverage. It stays inside the current hexagonal layering and introduces no new runtime dependencies.
