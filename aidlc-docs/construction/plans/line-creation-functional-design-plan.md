# Functional Design Plan — Line Creation (U1)

**Stage**: CONSTRUCTION - Functional Design
**Unit**: U1 — Line Creation
**Date**: 2026-12-13T18:26:00Z
**Inputs**: `unit-of-work.md`, `unit-of-work-story-map.md`, `application-design/`, `requirements.md`, `stories.md`

---

## Unit Context

One unit covering all seven stories. Business logic spans the document aggregate (identity, lines, resolution), commands (undo/redo), schema validation and migration, click semantics (draft state machine) and rendering policy (culling, preview). Technology-agnostic design, expressed against the contracts already approved.

---

## Execution Steps

- [ ] 1. Load unit definition, story map, application design and requirement identifiers
- [ ] 2. Confirm business rules with the user answers below
- [ ] 3. Model the document workflow (click → endpoint → commit → chain → undo)
- [ ] 4. Define the draft state machine transitions and guards
- [ ] 5. Define persistence rules: schema, migration, validation, counter invariants
- [ ] 6. Identify testable properties per PBT-01
- [ ] 7. Write `business-logic-model.md`
- [ ] 8. Write `business-rules.md`
- [ ] 9. Write `domain-entities.md`
- [ ] 10. Write `frontend-components.md`
- [ ] 11. Cross-check every story acceptance criterion against a rule or model element
- [ ] 12. Update `aidlc-state.md` and append the audit entry

---

## Mandatory Artifacts

- [ ] `aidlc-docs/construction/line-creation/functional-design/business-logic-model.md`
- [ ] `aidlc-docs/construction/line-creation/functional-design/business-rules.md`
- [ ] `aidlc-docs/construction/line-creation/functional-design/domain-entities.md`
- [ ] `aidlc-docs/construction/line-creation/functional-design/frontend-components.md` (unit includes UI)
- [ ] Testable properties section (PBT-01)

---

## Question Categories Evaluated

| Category | Status |
|---|---|
| Business logic modeling | Applicable — answered below |
| Domain model | Applicable — entity relationships fixed by Application Design; remaining questions concern equality and duplication |
| Business rules | Applicable — duplication, coincidence, caps, undo grouping |
| Data flow | Applicable — click-to-commit, save/load already designed; no new questions |
| Integration points | Not applicable — no external systems, no network, no API |
| Error handling | Applicable — load caps and rejection strategy |
| Business scenarios | Applicable — chained undo and preview snapping |
| Frontend components | Applicable — canvas interaction and preview feedback |

---

## Questions

Please answer each question by writing the letter after the `[Answer]:` tag. If no option fits, choose the last option and describe your preference on the same line.

## Question 1
Should the user be able to draw a second line between the same two points (either direction)?

A) Allow duplicates — CAD-style freedom; two lines may share identical endpoints

B) Reject duplicates — drawing a line whose endpoint pair already exists is ignored, and the existing line stays

C) Reject exact duplicates but allow the reversed pair (`A→B` may exist alongside `B→A`)

X) Other (please describe after [Answer]: tag below)

[Answer]: 

## Question 2
Two distinct points can share the same coordinates (both created at the same position). Should a line between them be allowed?

A) Allow it — identity is what matters; a zero-pixel line is acceptable

B) Reject it — treat equal coordinates as a zero-length line even though the identifiers differ

C) Allow it but mark it visually as degenerate (for example a dashed stroke) until moved

X) Other (please describe after [Answer]: tag below)

[Answer]: 

## Question 3
Should loading enforce an upper bound on document size?

A) No cap — a local file is user-owned; validation only checks integrity and finiteness

B) Cap the number of points and lines (for example 1,000,000 each) and reject larger documents with a typed error

C) Cap only the line count, since lines are the new entity

X) Other (please describe after [Answer]: tag below)

[Answer]: 

## Question 4
When several lines are chained and then undone, how should undo behave?

A) One undo per line — each committed line is its own history entry, in reverse commit order (as approved; confirm)

B) Group a whole chained run into one undo entry

C) Undo removes only the last line but keeps chained drafts alive

X) Other (please describe after [Answer]: tag below)

[Answer]: 

## Question 5
Between the first and second click, should the rubber-band endpoint snap visually to a nearby point?

A) Yes — the preview terminates at the snapped point and the snap indicator shows while within 10 px, so the user sees the exact target before clicking

B) No — the preview follows the raw cursor and only the snap indicator communicates the target

X) Other (please describe after [Answer]: tag below)

[Answer]: 
