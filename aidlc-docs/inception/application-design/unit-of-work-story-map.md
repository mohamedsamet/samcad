# Unit of Work — Story Map

**Stage**: INCEPTION - Units Generation
**Decomposition**: One unit (U1 — Line Creation)

---

## Story Assignment

| Story | Title | Type | Unit | Primary components | Acceptance stage |
|---|---|---|---|---|---|
| LS-001 | Create a line between two points | Journey | U1 | `presentation::canvas`, `adapters::ui`, `core::document` | Interaction build step; verified by unit + kittest |
| LS-002 | Chain and cancel line creation | Journey | U1 | `presentation::canvas::LineDraft`, `adapters::ui::app` | Interaction build step; verified by kittest |
| LS-003 | Undo and redo a line | Journey | U1 | `core::command`, `application::drawing` | Domain build step; verified by unit + stateful PBT |
| LS-004 | Save and reopen drawings with lines | Journey | U1 | `core::format`, `application::save`, `application::load` | Persistence build step; verified by unit + round-trip PBT + kittest |
| EN-001 | Stable point identity | Enabler | U1 | `core::document` | Domain build step; verified by unit + PBT |
| EN-002 | `.samcad` migration v1 → v2 | Enabler | U1 | `core::format`, `application::load` | Persistence build step; verified by fixtures + round-trip |
| EN-003 | Property-based generators and properties | Enabler | U1 | test modules across `core` and `application` | Continuous; completed at Build and Test |

**Coverage**: 7 of 7 stories assigned. No story is split across units because only one unit exists.

---

## Requirement Coverage Through Units

| Requirement | Story | Unit |
|---|---|---|
| FR-1 Tool activation | LS-001 | U1 |
| FR-2 First endpoint | LS-001 | U1 |
| FR-3 Second endpoint | LS-001 | U1 |
| FR-4 Preview | LS-001 | U1 |
| FR-5 Chaining | LS-002 | U1 |
| FR-6 Stable identity | EN-001 | U1 |
| FR-7 Line entity and fallback | EN-001 | U1 |
| FR-8 Persistence/migration | LS-004, EN-002 | U1 |
| FR-9 Undo granularity | LS-003 | U1 |
| FR-10 Rendering/config | LS-001 | U1 |
| FR-11 Dirty flag | LS-003, LS-004, EN-001 | U1 |
| DM-1 … DM-4 | EN-001, EN-002 | U1 |
| NFR-1 … NFR-7 | LS-001 … EN-003 | U1 |

---

## Construction Loop Impact

Because there is one unit, the per-unit construction stages run exactly once:

```text
Units Generation
    |
    v
Functional Design (U1) -> NFR Requirements (U1) -> NFR Design (U1)
    |
    v
Code Generation (U1, planning + generation)
    |
    v
Build and Test
    |
    v
Archive and Reset
```

Infrastructure Design remains skipped per the approved execution plan.

---

## Validation Record

- [x] Every approved story is assigned to a unit
- [x] Every requirement identifier is reachable through the story map
- [x] No unit depends on a later unit
- [x] No module dependency cycle is introduced
- [x] Single unit matches the approved decomposition answer (Q1 = C)
- [x] Enablers sit with the code they protect (Q2 = A)
- [x] Per-unit quality gate recorded (Q4 = A)
- [x] CI additions scheduled for Build and Test (Q5 = B) and recorded as mandatory there
