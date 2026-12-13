# Story Planning — Clarification

**Follow-up to**: `aidlc-docs/inception/plans/story-generation-plan.md`
**Reason**: Answer to Question 6 was "X — i didn t understand the question", so it must be clarified before the plan can be approved.

---

## Background (plain explanation)

Some of the work for this feature is never seen by the person drawing. Three examples:

1. **Stable point identity** — today a point is just its position, and a line would have to remember "point number 3 in the list". Inserting or deleting a point would then silently re-point the line at the wrong geometry. Giving each point a permanent ID fixes that, but the user never sees an ID.
2. **File migration** — `.samcad` files written by the current version contain only points. Files written after this feature also contain lines and point IDs. Someone has to make old files still open. The user only sees "my old drawing opened fine".
3. **Property-based test generators** — the test setup that produces random drawings to prove lines survive save/load. It is test infrastructure; it never ships in the UI.

These are called **enablers**: work that is required for the visible behaviour to be correct, but that has no standalone user-visible outcome.

The question is only about **where this work lives in `stories.md`** — not whether it gets done. All of it is already fixed in the approved requirements (FR-6, FR-8, NFR-6).

---

## Question

How should enabler work (stable point IDs, the `.samcad` v1 → v2 migration, `proptest` generators) appear in the user stories document?

A) **As enabler stories** — tagged `[Enabler]`, written in the same story shape, with a user-value sentence framed around what the user indirectly gets ("my saved drawings survive the upgrade"). Each has its own acceptance criteria.

B) **As a separate "Enablers" section** at the end of `stories.md` — listed as short technical items with acceptance criteria, but kept out of the numbered user-story list so the story list stays purely user-visible.

C) **Not in `stories.md` at all** — the stories only describe user-visible behaviour, and enablers are handled later in Functional Design and Code Generation.

X) Other (please describe after [Answer]: tag below)

[Answer]: A
