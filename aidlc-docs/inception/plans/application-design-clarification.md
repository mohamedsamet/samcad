# Application Design — Clarification

**Follow-up to**: `aidlc-docs/inception/plans/application-design-plan.md`
**Reason**: Answer analysis found two contradictions with the approved requirements/stories, one ambiguous answer, and one question that needs explaining.

---

## How answers were read

| Q | Answer | Status |
|---|---|---|
| 1 | A — identifier inside `Point` | Accepted |
| 2 | C — line stores coordinates only | **Contradicts approved requirements** (see below) |
| 3 | X — "as close as possible of the line and it should not live after the line creation" | **Ambiguous** (see below) |
| 4 | C — random identifiers | **Contradicts approved requirements** (see below) |
| 5 | A — extend `CanvasAction` | Accepted |
| 6 | A — `DocumentData::validate` | Accepted |
| 7 | "what is culling" | Needs explanation, then an answer |

---

## Contradiction 1 — Line model (Question 2 = C)

Answer C means `Line { id, start: Point, end: Point }`: the line keeps its own coordinates and forgets which point markers it connects.

That directly conflicts with what was approved earlier:

- **Requirement Q4 = C** ("references by point identity (stable IDs), so lines survive reordering") — `requirements.md` FR-6 and FR-7.
- **Story EN-001** requires lines to resolve endpoints by identifier and fall back to cached coordinates when a point is missing.
- **Story LS-002 AC-2** requires chained lines to reference the *same shared point*, not merely share the same coordinates.
- **Requirement Q10 = B** only makes sense if a line knows which point it depends on; otherwise "keep the line using its last known coordinates" has no trigger.

With answer C, moving or editing a point later would leave its existing lines behind, and the shared-vertex guarantee of chaining would be visual only.

## Contradiction 2 — Identifier allocation (Question 4 = C)

Answer C means random identifiers (UUID-style) for each point and line.

That conflicts with:

- **Requirement DM-1**: identifiers are *document-scoped, monotonically increasing*, and explicitly "not reused within a document".
- **Story EN-001 AC-1**: "identifiers increase monotonically within the document".
- **NFR-4 / approved scope**: "No new crate-level dependencies beyond those required for testing" — Rust's standard library has no RNG, so random IDs require adding `uuid` or `rand` as a runtime dependency.
- **EN-003**: generators and round-trip properties assume deterministic identifier sequences.

Random identifiers are technically viable, but they change the approved baseline: requirements DM-1/EN-001 would need rewriting and a runtime dependency added.

## Ambiguity — Draft ownership (Question 3 = X)

The answer reads: "it should live as close as possible of the line and it should not live after the line creation".

Two different readings, and they lead to different designs:

1. **Clear on commit, re-seeded for chaining** — the pending selection is cleared the moment a line is committed, and because the approved requirements chain line creation (FR-5), a *new* draft is immediately seeded with the committed end point. Nothing from the previous line survives except as the next line's start.
2. **No draft exists at all** — each click is handled statelessly. This is not achievable with the approved interaction model: between first and second click the start point must be remembered, and the rubber band must know where to start.

If reading 1 is intended, the location question is really about ownership: presentation value held by the app (A), state on the drawing controller (B), or ad-hoc fields in the app (C).

## Explanation — What is culling? (Question 7)

Culling means **not drawing what cannot be seen**. The canvas is an infinite world; only the rectangle currently visible on screen matters. Before painting a point or line, the renderer checks whether it falls inside that visible rectangle (plus a small margin) and skips it if not. Without culling, every pan or zoom frame would process the entire drawing, so a file with 10 000 lines would stutter.

Points already do this (`for_each_point` is called with a visible-rect test in the canvas adapter). The question is whether lines should use the same approach and where the rubber-band preview is painted.

---

## Follow-up Questions

Please answer each question by writing the letter after the `[Answer]:` tag.

## Question A
Line model — keep identity references (as approved) or switch to coordinate-only lines and update the requirements and stories?

A) Keep the approved model — line stores point identifiers plus cached coordinates, so it resolves to its points and can fall back when a point is missing (the recommended option; no requirement changes)

B) Switch to coordinate-only lines (`Line { id, start: Point, end: Point }`) — and update FR-6, FR-7, EN-001, LS-002 AC-2 and requirement answer Q4 accordingly, accepting that lines no longer follow their points

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question B
Identifier allocation — where do identifiers come from?

A) Persisted monotonic counters (`next_point_id`, `next_line_id` in the document schema), matching DM-1 and EN-001 as approved

B) Derived on load as `max(id) + 1` — no new schema fields, but a deleted highest identifier can be reused later

C) Random UUID-style identifiers — requires updating DM-1 and EN-001 and adding a runtime dependency such as `uuid`

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question C
Draft ownership — given that the start of a pending line must be remembered between two clicks, and chaining immediately seeds the next line, where should that draft state live?

A) `presentation::canvas::LineDraft` value owned by `SamcadApp`; cleared on commit and immediately re-seeded from the committed end point for chaining

B) In `application::DrawingController`, next to the document and undo history

C) As `Option<PointId>` fields directly on `SamcadApp`, with the rules written in the UI code

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question D
Line rendering — with culling explained above, which approach?

A) Cull lines with the same visible-rectangle test as points, and paint the rubber band in the same layer after committed lines

B) Do not cull lines in this iteration; paint the rubber band in a foreground layer

C) Cull only when a drawing exceeds a threshold; paint the preview only on frames where the pointer moved

X) Other (please describe after [Answer]: tag below)

[Answer]:  A
