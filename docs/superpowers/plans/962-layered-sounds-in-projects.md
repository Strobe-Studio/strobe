# Layered sounds in projects, scenes and code
<!-- dangle: depends=961 -->

This is part 3 of the old plan 302. Engine and effects are 302 and 961. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md` ("Sounds made of layers"), `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-core/src/layered.rs`, `project.rs`, `check.rs`, `crates/strobe-player/src/settings.rs`, `crates/strobe-game/src/host.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Layered sounds belong in projects: scenes and game code play them like any sound, `strobe check` finds mistakes, and recordings count as used.

## Files

- `crates/strobe-core/src/project.rs`, `check.rs`, and `layered.rs` if it needs loading
- `crates/strobe-player/src/settings.rs` — the ending of sounds
- `crates/strobe-game/src/host.rs` — sound names
- the template's `project-layout` skill — recordings of layers go into a folder with the sound's name
- tests in `crates/strobe-core`, `crates/strobe-player`, `crates/strobe-game`

## In the project

- `kind` gives `sound` for `.sound.yaml`.
- `strobe check`: broken files with their line, missing recordings, and `rifle.wav` beside `rifle.sound.yaml` ("Code cannot tell them apart. Rename one."). The recordings of a layered sound count as used (Library's "Used in" and renames later rely on this).
- Scenes: `{src: audio/rifle.sound.yaml, at: 13}`. Code: `this.sound("rifle")`.
- The ending of sounds in `settings.rs` (300) applies to layered sounds too.
- The template's `project-layout` skill names the rule: recordings of layers go into a folder with the sound's name.

## Tests

- A project with a layered sound loads; scenes with `{src: audio/rifle.sound.yaml, at: 13}` and game code `this.sound("rifle")` find and play it.
- `strobe check` reports each case above with file and line; missing recording; the `rifle.wav` beside `rifle.sound.yaml` message with the next step.
- Recordings of a layered sound count as used.
- Sound ending settings from 300 apply to a layered `Take`.
- `strobe check` on a valid layered project prints nothing.

## Left out

Commands (303), page (305), asking AI (306), a place chosen by game/map, compressors, sounds in browsers (450).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test layered` and `cargo test -q -p strobe-sound`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
