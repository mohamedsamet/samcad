# Workflow Archive and Reset

**Purpose**: Close a completed AI-DLC workflow, preserve its state and audit trail, and leave `aidlc-docs/` ready for the next story.

This file is deployed by the `bs-aidlc-workflow` plugin as a Business Services extension. It is not upstream AI-DLC content and is replaced on `aidlc-init --merge` / `-Merge`.

## Preconditions

- Build and Test is complete.
- Operations is complete when that stage was executed.
- The user explicitly approved the archive plan.
- `aidlc-docs/aidlc-state.md` exists.

## Inputs

| Input | Source | Required |
| --- | --- | --- |
| `story_name` | `aidlc-state.md` `## Requirement Source` (`docs/<story_name>/...`) or the user | Yes |
| `source_ref` | `docs/<story_name>/` | No — derived from `story_name` |
| `final_stage` | `aidlc-state.md` `## Current Stage`, or the last completed stage | No |

## Procedure

1. **Validate the name.** It must match `^[a-z0-9][a-z0-9-]*$`. Reject path separators, `..`, whitespace, absolute paths and empty names.
2. **Resolve paths.** `archive_dir = aidlc-docs/archive/<story_name>/`; `source_ref = docs/<story_name>/`.
3. **Check for an existing archive.** If `archive_dir` exists and is not empty, stop and ask the user to choose: replace it with `--force`, pick another name, or cancel. Never overwrite silently.
4. **Log the archive.** Append an entry to `aidlc-docs/audit.md` with the ISO timestamp, the user's approval, the source reference, and the archive path. This entry moves with the audit file.
5. **Create the archive directory.**
6. **Write `archive_dir/ARCHIVE.md`** with the source reference, archived timestamp, final stage, status, and contents table.
7. **Move the active artifacts** into `archive_dir`:
   - `aidlc-docs/aidlc-state.md`
   - `aidlc-docs/audit.md`
   - `aidlc-docs/inception/`
   - `aidlc-docs/construction/`
   - `aidlc-docs/operations/`

   Do not move `aidlc-docs/archive/`.
8. **Update the index.** Append a row to `aidlc-docs/archive/index.md`; create the header if the file does not exist.
9. **Verify.** `aidlc-docs/aidlc-state.md` and `aidlc-docs/audit.md` must no longer exist; the archive must contain both. The index must contain the new row.
10. **Report.** Archive path, source reference, final stage, and the fresh-start behaviour.

## ARCHIVE.md template

```markdown
# AI-DLC Archive: <story_name>

- **Source reference**: [docs/<story_name>/](../../../docs/<story_name>/)
- **Archived at**: <ISO-8601 timestamp>
- **Final stage**: <final_stage>
- **Workflow status**: Completed

## Source

The requirements and supporting material for this workflow live in `docs/<story_name>/`.
This archive is a reference snapshot; the source folder is not copied or modified.

## Contents

| Artifact | Purpose |
| --- | --- |
| `aidlc-state.md` | Final workflow state at archive time |
| `audit.md` | Complete interaction log |
| `inception/` | Requirements, stories, design and plans |
| `construction/` | Unit designs, code summaries, build and test |
| `operations/` | Operations artifacts, if any |

## Notes

- The next workflow starts fresh: `aidlc-docs/aidlc-state.md` and `aidlc-docs/audit.md` are created anew directly under `aidlc-docs/`.
- Previous archives are listed in `../index.md`.
```

## Index template

```markdown
# AI-DLC Archive Index

| Story | Source | Archived at | Final stage |
| --- | --- | --- | --- |
| [line-creation](line-creation/ARCHIVE.md) | [docs/line-creation/](../../docs/line-creation/) | 2026-12-13T12:00:00Z | Build and Test |
```

## Safety

- Never move `aidlc-docs/archive/` into an archive.
- Never modify or delete the source folder under `docs/`.
- Never archive incomplete work.
- Never overwrite an existing archive without explicit `--force` approval.
- Keep the audit entry: it is the record of the archive action.
