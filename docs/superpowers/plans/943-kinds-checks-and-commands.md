# Kinds: checks and map commands
<!-- dangle: depends=942 -->

This is part 2 of the old plan 942. File/values/full_map are 942; window UI is 945. Do not write it here.

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/settings.md` ("Adding a setting or a command"), `docs/design/command-line.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/check.rs`, `crates/strobe-cli/src/tools.rs`, `crates/strobe-cli/src/main.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Tell people and agents about mistakes in kinds and objects, and list kinds and filled-in objects from the command line and MCP.

## Files

- `crates/strobe-core/src/check.rs`
- `crates/strobe-core/src/maps.rs` only if a command helper is needed
- `crates/strobe-cli/src/tools.rs` and `src/main.rs` (if the command is not already registered)
- new `crates/strobe-cli/tests/kinds.rs`
- `docs/design/command-line.md` / `docs/design/settings.md` entries if a new command needs listing there

## Checks

`strobe check` says, with file and line where a file is involved:

- an unknown kind, with the nearest name;
- a value of the wrong type or outside its limits;
- a link to an object of another kind;
- a row that the table does not have.

An object with no kind is fine.

## Commands

- `strobe map kinds [--json]` lists kinds with their fields.
- `strobe map objects <map> [--kind start]` lists objects, filled in (using `full_map`).
- Add both as tools to the `TOOLS` list in `crates/strobe-cli/src/tools.rs` (plan 067), so MCP gets them too. Each tool's help has examples that run; mistakes say what to do next.
- `docs/design/settings.md` / `command-line.md`: add any missing entry needed by these commands.

## Tests

In `crates/strobe-cli/tests/kinds.rs`:

- `strobe map kinds` and `--json` list the kinds and their fields.
- `strobe map objects` lists objects with kind defaults filled in; `--kind start` filters.
- Each check message above appears with the right line and nearest-name suggestion.
- Help output for both tools includes an example that runs.
- The MCP tool list test stays in sync if there is one.

## Left out

Window UI (945), a page to edit kinds, kinds with their own code, tile types.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test kinds`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
