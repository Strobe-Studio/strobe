# Sound style and sound skills
<!-- dangle: depends=963 -->

This is part 3 of the old plan 303. Look/make are 303; change/editor are 963. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md`, `docs/design/settings.md`, the template's `AGENTS.md`, `docs/art-style.md` and the template's skills `sounds`/`documents` if any exist, `crates/strobe-core/src/project.rs` (`STARTERS`), `.agents/skills/verify/SKILL.md`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Every new project says how it should sound, and the skills tell an agent how to make and change sounds.

## Files

- `crates/strobe-core/src/project.rs` — `STARTERS`
- the template's `AGENTS.md`
- new starter `docs/sound-style.md` (beside `art-style.md`)
- new template skill `sounds`, and update skill `documents` if it lists project docs
- copies in `examples/first-bounce` (and any other template copy)
- a test in `crates/strobe-cli/tests/sound.rs` or existing skill/docs test

## The sound style

- `docs/sound-style.md` is a starter beside `art-style.md`, at most 40 lines, with headings to fill in:
  - real or 8-bit;
  - music by place (mood, speed, instruments);
  - effects;
  - how loud, compared with the loudest;
  - what to avoid;
  - approved examples.
- It starts with: "Say here how it should sound and what to leave out."
- A project made before does not get one by itself: only `STARTERS` for new projects includes it.

## AGENTS.md of the template

Add: "Before anything that is seen, read `docs/art-style.md`. Before anything that is heard, read `docs/sound-style.md`, if it is there."

## The skill `sounds`

At most 80 lines:

- read the style;
- when one recording with a file beside it is enough (300) and when layers are better;
- what the layers of a shot, a step, a door and an explosion are;
- words into numbers:
  - "heavier": lower `pitch` of the body, a longer `thump`, not only louder;
  - "further away": `distance`;
  - "sharper": `punch`, `above` of the crack;
- look before and after (`strobe sound look`);
- never write over a recording;
- the person decides by ear, so say which file to listen to.

## Tests

- Every example of the skill is read by a test (extend the existing skill/example check if there is one).
- A new project has `docs/sound-style.md`, and `strobe check` prints nothing.
- A project made before does not get `docs/sound-style.md` added.
- The template's `AGENTS.md` contains the sound-style sentence; copies match.

## Left out

The page (305), asking AI for a layer (306), checking a project against its sound style.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test sound`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
