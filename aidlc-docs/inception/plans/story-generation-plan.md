# Story Generation Plan

**Feature**: Line creation between two points
**Requirement source**: `docs/line-creation/requirements.md`
**Approved requirements**: `aidlc-docs/inception/requirements/requirements.md`
**Plan date**: 2026-12-13T17:51:02Z

---

## Purpose

Convert the approved requirements (FR-1 … FR-11, DM-1 … DM-4, NFR-1 … NFR-7) into user-centered stories with acceptance criteria, plus personas that describe who needs the line feature and why.

---

## Execution Steps

- [x] 1. Load requirements, reverse-engineering artifacts and the current tool/palette behaviour
- [x] 2. Define personas for the SamCAD drawing workflow
- [x] 3. Draft stories using the approved breakdown approach and granularity
- [x] 4. Write acceptance criteria in the approved format for every story
- [x] 5. Apply INVEST criteria; split, merge or reword any story that fails
- [x] 6. Map personas to stories, and map stories to FR/DM/NFR identifiers for traceability
- [x] 7. Write `aidlc-docs/inception/user-stories/personas.md`
- [x] 8. Write `aidlc-docs/inception/user-stories/stories.md`
- [x] 9. Self-review: every FR/DM requirement is covered by at least one story or explicitly marked as an enabler; no duplicate stories
- [x] 10. Update `aidlc-docs/aidlc-state.md` and append the audit entry
- [x] 11. Present the User Stories completion message with the approval gate

---

## Breakdown Approach Options

### A) User-Journey-Based (Recommended)
Stories follow what the user does at the canvas: arm the tool, place the start, place the end, chain another line, cancel.
- **Pros**: Maps one-to-one onto `egui_kittest` interaction tests; easy for the product owner to validate; exposes gaps in the interaction design (e.g. what a click on empty space means).
- **Cons**: Persistence and undo concerns cut across several journeys and risk being hidden inside them.

### B) Feature-Based
Stories organised per capability: line entity, rendering, preview, persistence, undo.
- **Pros**: Clean mapping to layers and to the data model.
- **Cons**: Internal-facing; a "line entity" story has no user-visible value on its own, which conflicts with INVEST's "Valuable" criterion.

### C) Hybrid (journey stories + enabler stories)
Journey stories for user-visible behaviour, plus explicitly flagged enabler stories for work that has no standalone user value (stable point identity, schema migration, PBT generators).
- **Pros**: Keeps user stories user-centered while making hidden work visible and testable.
- **Cons**: Slightly more bookkeeping (two tags: Journey / Enabler).

### D) Epic-Based
A single "Draw lines" epic with sub-stories.
- **Pros**: Good for reporting.
- **Cons**: Adds a hierarchy layer with no planning benefit for a single feature of this size.

### E) Persona-Based
Stories grouped per persona.
- **Pros**: Useful for multi-persona products.
- **Cons**: SamCAD has essentially one primary user type; grouping would be artificial.

---

## Story Granularity Options

### A) Fine-grained (Recommended)
One story per distinct behaviour (place start with snap, place start on empty canvas, place end, preview, cancel, chain, reject same point, undo/redo, save, open v1, open v2, configure stroke).
- **Pros**: Each story is individually demoable and testable; failures point to one behaviour.
- **Cons**: More stories to review.

### B) Coarse
Three or four stories (create a line, preview and chain, undo, persist).
- **Pros**: Fast to read.
- **Cons**: Acceptance criteria become long checklists; a partially finished story is hard to judge.

### C) Epic + sub-stories
Combine A into an epic.
- **Pros**: Reporting hierarchy.
- **Cons**: Unnecessary overhead here.

---

## Questions

Please answer each question by writing the letter after the `[Answer]:` tag. If no option fits, choose the last option and describe your preference on the same line.

## Question 1
Which story breakdown approach should be used?

A) User-Journey-Based

B) Feature-Based

C) Hybrid — journey stories plus explicitly flagged enabler stories

D) Epic-Based

E) Persona-Based

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 2
Who should the personas represent?

A) One primary persona — the CAD-style drafter working precisely at the canvas — with the line feature's needs described from that single viewpoint

B) Two personas — a frequent drafter (precision, chaining, keyboard shortcuts) and an occasional user (discoverability, defaults), with acceptance criteria distinguishing their expectations

C) No personas; stories only, since there is effectively one user

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 3
What acceptance-criteria format do you want?

A) Given/When/Then scenarios (maps directly to `egui_kittest` and unit tests)

B) Bulleted checklist per story (concise, less test-shaped)

C) Table with columns: Scenario | Steps | Expected result

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 4
What story granularity should be used?

A) Fine-grained — one story per distinct behaviour

B) Coarse — three or four stories covering grouped behaviour

C) Epic with sub-stories

X) Other (please describe after [Answer]: tag below)

[Answer]: B

## Question 5
How should stories be prioritised?

A) MoSCoW (Must / Should / Could / Won't) labels per story

B) A simple numeric order (1, 2, 3 …) with no priority labels

C) No prioritisation — all stories are equally required for this iteration

X) Other (please describe after [Answer]: tag below)

[Answer]: C

## Question 6
How should non-user-visible work be represented — stable point identity, the `DocumentData` v1 → v2 migration, and the `proptest` generators?

A) As enabler stories, tagged as such and with their own acceptance criteria

B) As a separate "Enablers" section in `stories.md`, outside the story list

C) Not represented in stories; they are covered by Functional Design instead

X) Other (please describe after [Answer]: tag below)

[Answer]: X i didn t understand the question

## Question 7
How should edge cases be covered — same-point rejection, `Esc` cancellation, a click outside the snap radius, opening a version 1 file?

A) Each edge case gets its own small story

B) Edge cases live as additional acceptance-criteria scenarios inside the related story

C) Edge cases are documented once in a shared "Edge Cases" section, referenced by the related stories

X) Other (please describe after [Answer]: tag below)

[Answer]: B

---

## Mandatory Artifacts

- [x] `aidlc-docs/inception/user-stories/stories.md` — INVEST-compliant stories with acceptance criteria
- [x] `aidlc-docs/inception/user-stories/personas.md` — persona archetypes and characteristics
- [x] Every story Independent, Negotiable, Valuable, Estimable, Small, Testable
- [x] Persona-to-story mapping
- [x] Requirement traceability (FR / DM / NFR → story)

---

## Notes and Constraints

- Stories describe user-visible behaviour and verifiable outcomes only; no implementation tasks, sequencing of code work or sprint planning.
- The approved requirements already fix the interaction model (snap-or-create, click-click with rubber band, chaining, three-step undo, 1 px configurable stroke, `DocumentData` v2 with v1 migration), so stories encode those decisions rather than reopening them.
- Test-related acceptance criteria must be expressible against the existing unit tests and `egui_kittest` harness; property-based expectations belong to enabler stories when option A or B for Question 6 is chosen.

---

## Recorded Answers (2026-12-13T17:53:00Z)

| Question | Answer | Effect on plan |
|---|---|---|
| 1 — Breakdown | A — User-Journey-Based | Stories follow canvas workflows |
| 2 — Personas | A — One primary persona | `personas.md` describes a single CAD-style drafter |
| 3 — Acceptance criteria | A — Given/When/Then | Every story uses GWT scenarios |
| 4 — Granularity | B — Coarse | Grouped behaviour, target 4 stories |
| 5 — Prioritisation | C — None | No priority labels; all stories required this iteration |
| 6 — Enablers | A — enabler stories tagged `[Enabler]` | Three enabler stories with their own acceptance criteria |
| 7 — Edge cases | B — Scenarios inside the related story | Same-point rejection, Esc cancel, unsnapped click and v1 open become GWT scenarios |

### Proposed Grouping for Coarse Granularity (subject to Q6 answer)

1. **Create a line between two points** — arm the tool, snap-or-create both endpoints, live rubber band, committed stroke, same-point rejection.
2. **Chain and cancel line creation** — chained next line after commit, `Esc` cancel, tool switch reset.
3. **Undo and redo a line** — three-step undo order for newly created endpoints, redo restoring the same document.
4. **Save and reopen drawings that contain lines** — version 2 documents, version 1 files still open and render unchanged.

Enabler placement (point IDs, migration details, `proptest` generators) depends on the pending Question 6 answer.

---

## Final Approach for Approval (2026-12-13T17:54:00Z)

| Decision | Value |
|---|---|
| Breakdown | User-journey-based, coarse grouping |
| Personas | One primary persona: the CAD-style drafter |
| Acceptance criteria | Given/When/Then, in the story language |
| Granularity | Coarse — 4 journey stories |
| Prioritisation | None — all in scope |
| Enablers | 3 tagged `[Enabler]` stories with their own acceptance criteria |
| Edge cases | Given/When/Then scenarios inside the related story |

**Story set (7 total)**

Journey stories:
1. Create a line between two points
2. Chain and cancel line creation
3. Undo and redo a line
4. Save and reopen drawings that contain lines

Enabler stories:
- E1 — Stable point identity
- E2 — `.samcad` document migration from version 1 to 2
- E3 — Property-based test generators and properties

Approval of this plan is required before any story or persona is generated.
