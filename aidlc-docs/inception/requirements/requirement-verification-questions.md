# Requirements Verification Questions

Requirement source: `docs/line-creation/requirements.md` — "add the functionality to draw a line from and existing two point".

Context gathered from the codebase before asking:

- `Document` stores only `Vec<Point>`; there is no line entity.
- `Tool::Line` already exists in the toolbar, but `click_action` returns `None` for it, so selecting it currently does nothing.
- Clicking is already "sticky": the pointer snaps to any existing point within `SNAP_RADIUS_PX = 10` screen pixels, and the snapped world coordinates are what get used.
- Points persist in `.samcad` files through `DocumentData { version: 1, points }`.
- Undo/redo is command-based (`AddPointCommand`), and the dirty flag compares the point list against the saved baseline.

Please answer each question by writing the letter after the `[Answer]:` tag. If no option fits, choose the last option and describe your preference in the same line.

## Question 1
This is a brownfield workspace with no reverse-engineering artifacts, so AI-DLC defaults to a full Reverse Engineering stage (business overview, architecture, code structure, API docs, component inventory, interaction diagrams, technology stack, dependencies). The requested feature is small and localized.

Should Reverse Engineering run?

A) Skip it — the feature is small and the codebase is already understood; go straight to Requirements Analysis and Workflow Planning

B) Run a full Reverse Engineering stage and produce all artifacts before continuing

C) Run it but limit the artifacts to what this feature needs

X) Other (please describe after [Answer]: tag below)

[Answer]: B

## Question 2
How should the user create a line between two existing points?

A) Click the first existing point, then click the second existing point

B) Press on the first point, drag to the second point, release

C) Click the first point, then click the second, with a live preview following the cursor between clicks

D) Both click-click and press-drag-release are supported

X) Other (please describe after [Answer]: tag below)

[Answer]: C, noting that there is a snappy behaviour on the point when cursor is very close so use that function to pick the point

## Question 3
What should happen when a click is not within the 10 px snap radius of an existing point?

A) Ignore the click and wait for a valid point; the line requires two existing points

B) Use the raw cursor position as the endpoint, creating an implicit endpoint that is not a point marker

C) Create a new point marker at the clicked position and use it as the endpoint

X) Other (please describe after [Answer]: tag below)

[Answer]: C

## Question 4
How should a line store its endpoints?

A) Two world coordinates inline (`Line { start: Point, end: Point }`); the line is independent of point markers once created

B) Indices of the two entries in `Document::points` (`Line { start_index, end_index }`); the line is bound to those point markers

C) References by point identity (stable IDs assigned to points), so lines survive reordering

X) Other (please describe after [Answer]: tag below)

[Answer]: C

## Question 5
Should lines be saved into `.samcad` files?

A) Yes — add `lines` to `DocumentData`, bump `DocumentData::CURRENT_VERSION` to 2, and migrate version 1 files (points load, lines empty)

B) Yes — add `lines` with a serde default and no version bump; older builds ignore the field

C) No — lines are session-only for now

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 6
What should a single Undo do after a line is created?

A) Remove the whole line in one step (one command per line)

B) Remove the line, then a second Undo removes the second endpoint selection, then the first

C) Undo should not cover lines in this iteration

X) Other (please describe after [Answer]: tag below)

[Answer]: B

## Question 7
Should there be a visual preview while placing a line?

A) Yes — rubber-band line from the first point to the cursor

B) Yes — highlight the start point only, no rubber band

C) No preview

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 8
After a line is created, what should the Line tool do?

A) Stay active and reset, ready for the next line

B) Deselect the tool

C) Stay active and chain: the end point becomes the start of the next line

X) Other (please describe after [Answer]: tag below)

[Answer]: C

## Question 9
How should lines be rendered?

A) Same as points: 2 px white line, following the existing graphics configuration

B) 1 px white line to distinguish lines from point markers

C) A separate configurable colour/width in `GraphicsConfig`, with the existing white as the default

X) Other (please describe after [Answer]: tag below)

[Answer]: C with 1px width

## Question 10
If a point marker that a line depends on is deleted (for models B or C in Question 4), what should happen?

A) Delete the line as well

B) Keep the line using its last known coordinates

C) Deleting points and lines is out of scope for this request; do not implement deletion

X) Other (please describe after [Answer]: tag below)

[Answer]: B

## Question 11
What test coverage do you require for this feature?

A) Unit tests only (document, command, click action, serialization)

B) Unit tests plus the existing `egui_kittest` UI tests for the click sequence

C) No tests for this iteration

X) Other (please describe after [Answer]: tag below)

[Answer]: B

## Question 12
Security extension: should the security baseline be enforced for this project?

A) Yes — enforce all SECURITY rules as blocking constraints

B) No — skip all SECURITY rules

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 13
Resiliency extension: should the resiliency baseline be applied?

A) Yes — apply the resiliency baseline as directional, design-time guidance

B) No — skip the resiliency baseline (suitable for a local desktop drawing feature)

X) Other (please describe after [Answer]: tag below)

[Answer]: A

## Question 14
Property-based testing extension: should PBT rules be enforced?

A) Yes — enforce all PBT rules as blocking constraints

B) Partial — enforce PBT only for pure functions and serialization round-trips

C) No — skip all PBT rules

X) Other (please describe after [Answer]: tag below)

[Answer]: A
