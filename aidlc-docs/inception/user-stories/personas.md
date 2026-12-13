# Personas — SamCAD Line Creation

**Feature**: Create lines between two points
**Scope note**: A single primary persona was approved during story planning (answer Q2 = A). Secondary audiences are recorded at the end as explicitly out of scope, so their absence is a decision rather than an oversight.

---

## Primary Persona

### Amine — The Precision Drafter

**Summary**: A technically minded user who draws accurate 2D geometry at the canvas and expects CAD conventions to hold, even in a lightweight tool.

| Attribute | Detail |
|---|---|
| Role | Engineer/designer who drafts sketches and diagrams in SamCAD |
| Environment | Linux desktop, mouse with a scroll wheel, occasional trackpad use; works zoomed in on small features and zoomed out to survey the whole drawing |
| Experience | Comfortable with CAD tools and their conventions: snapping, chained drawing, undo, keyboard escape |
| Frequency | Multiple short sessions per week, each producing or revising a saved drawing |
| Technical comfort | High — understands files, formats and why an old drawing might fail to open |

**Goals**
- Connect existing geometry precisely, without introducing near-duplicate points.
- Draw several connected segments quickly without re-aiming at the same point each time.
- Trust that undo reverses exactly what was just done and nothing more.
- Reopen last week's drawing and see it unchanged.

**Behaviours**
- Works near existing points and relies on the visual snap indicator before clicking.
- Watches the canvas while drawing, not the toolbar, so a live preview is the primary feedback.
- Presses `Esc` when a drawing action starts going wrong.
- Saves often and keeps multiple `.samcad` files from earlier versions.

**Pain points with the current build**
- The Line tool is selectable but does nothing, which reads as a broken control.
- Without snapping for lines, a line would attach to a position a fraction of a pixel off the intended point.
- Without chaining, drawing a connected chain means re-acquiring the same point for every segment.
- Without preview, there is no way to confirm which point will be used before committing.

**Expectations of this feature**
- Clicking near a point always uses that point, never a nearby new one.
- A line visibly follows the cursor between the two clicks.
- Consecutive lines share the intended vertex with no duplicated markers.
- One undo removes the line; undo again reverses any points that the line created.
- Old drawings open silently and correctly; new drawings save with their lines intact.

**Definition of a good outcome for Amine**
> "I can connect two points in two clicks, chain a few segments without re-aiming, undo a mistake in one step, and my saved drawings still open the way I left them."

---

## Out of Scope (Deliberate)

The following audiences were considered and are not modelled for this feature:

- **Occasional user** — someone opening SamCAD once a month. Their needs (onboarding hints, tooltips, discoverability) are real but are not narrowed by this feature, which is a precision operation; modelling them separately would not change any acceptance criterion.
- **Reviewer/inspector** — someone reading a drawing without editing. Line creation does not affect their workflow; rendering expectations are already covered by Amine's acceptance criteria.
- **Automation/CLI consumer** — no scripting interface exists, and the feature introduces no new external interface.

If a future iteration adds onboarding or read-only distribution, these personas should be introduced then, with their own stories.
