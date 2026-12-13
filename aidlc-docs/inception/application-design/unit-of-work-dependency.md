# Unit of Work Dependency — Line Creation

**Stage**: INCEPTION - Units Generation
**Decomposition**: One unit (U1)

---

## Inter-Unit Dependency Matrix

| Unit | Depends on | Produces | Consumed by |
|---|---|---|---|
| U1 — Line Creation | — (none) | Feature, tests, CI updates | — |

There are no inter-unit dependencies because the approved decomposition contains a single unit. No sequencing, contract, versioning or rollback coordination between units is required.

---

## Intra-Unit Dependency Sequence

The dependencies that matter are internal, and they dictate the build order recorded in `unit-of-work.md`:

| Order | Layer / Module | Depends on | Why it must come first |
|---|---|---|---|
| 1 | `core::document` | `core::format` data types | Defines identity and geometry; everything else consumes it |
| 2 | `core::format` | — (pure data) | Version 2 schema must exist before conversion is written |
| 3 | `core::command` | `core::document` | Commands mutate the new entities |
| 4 | `core::ports` | `core::document` | Port signatures expose the new types |
| 5 | `application` | `core`, `presentation::Camera` | Controllers orchestrate commands and persistence |
| 6 | `presentation::canvas` | `core::document`, `core::ports` | Click semantics need identifiers and snap targets |
| 7 | `adapters::config` | `egui` | Stroke settings are adapter-level |
| 8 | `adapters::ui` | all inner layers | Wiring and painting come last |
| 9 | Tests / CI | all layers | Verify the assembled behaviour |

No cycle exists: inbound edges point from outer layers to inner ones only, matching the application design's dependency matrix.

---

## Integration Approach

- **Selected**: sequential, shared crate, with the build kept green after each internal step (answer Q3 = A).
- **No stubs, feature flags or branches are needed** because there is a single unit and a single maintainer.
- **Rollback**: the work lands as a commit series; reverting the series removes the feature. Documents written in version 2 remain readable by the new build only, so rollback of the binary also needs care with files saved during the interim — an accepted, documented risk for a local tool.

---

## Coordination Points

| Point | Coordination needed |
|---|---|
| Point identity | Every layer must use `PointId`; no positional indexing may remain in UI or application code |
| Schema version | `DocumentData::CURRENT_VERSION` is 2; the envelope stays 1 |
| Identifier counters | Only `Document` allocates; persistence validates counters |
| Draft state | Only `SamcadApp` owns `LineDraft`; presentation functions receive it by reference |
| Quality gates | fmt, clippy, build and tests must pass before Build and Test begins |

---

## Testing Checkpoints

| Checkpoint | Scope |
|---|---|
| After `core::format` | Schema round-trip and v1 migration unit tests |
| After `core::command` | `AddPointCommand`/`AddLineCommand` undo/redo unit tests |
| After `application` | Controller baseline, save and load tests |
| After `presentation::canvas` | `click_action` truth tables and `LineDraft` transitions |
| After adapters | `egui_kittest` journeys |
| Build and Test | Full suite, coverage gate, CI additions (dependency scan, seed logging) |

---

## Dependency Health Assessment

| Aspect | Assessment |
|---|---|
| Coupling | Low between units (one unit); medium internal coupling through `Document`, which is intentional as the aggregate root |
| Cycles | None |
| Contract stability | New internal types only; no public or external API |
| Parallelisation | Not applicable (single unit, single maintainer) |
| Failure isolation | Local file I/O is the only external boundary and already returns `Result` |
