# Small tactics: screen, window test and report
<!-- dangle: depends=595 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`, and the template's skills `game-code`, `game-testing`, `maps` and `scenes`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

This is part 3 of the old plan 591. Map, art and table are 591. Rules, enemy and battles are 595. Do not write them here.

## Goal

Finish `examples/small-tactics` with the on-screen game, a real-pointer window test, pictures to inspect, a performance check and the report that tells us what was awkward. Build it **as a user would**, by the skills, with `strobe test`, without changing the engine. Where the engine is wrong, mend it with a test of its own; where something is missing, note it and do not build it here.

## Files

- `examples/small-tactics/` — screen clips, buttons and game code using plans 595's rules
- `Play.test.tsx` — one test
- `crates/strobe-cli/tests/small_tactics.rs` — keep passing
- `crates/strobe-core/tests/examples.rs` — keep passing if examples are listed there
- `README.md` — one line (already added by 591 if it was there)
- small engine mendings only when a test proves a bug

## The screen

- Press a soldier: blue tiles where they can go (`reach`), red ones on whom they can hit (`sees` and the gun's range).
- Press a blue tile: they walk there.
- Press an enemy: they turn, shoot, the flash plays, a sound plays; a number flies up and fades; the health bar shrinks; at 0 they fall.
- A button "End turn" with its word as a setting, whose turn it is, health bars, "You won" or "You lost" with a button Again.
- The animation uses the clips from 591 and the rules/state from 595. Do not duplicate rule logic in clips.

## Tests and report

- In `Play.test.tsx`: press a soldier, a tile and an enemy with a real pointer; save pictures of each. Check by test assertions what state and order changed where possible; save the pictures for a person and say you did not judge the pictures by eye.
- Change the colour of one arm in its clip: a picture shows it in every movement.
- Print the time of a step with everything on the stage, in a release build; over 4 ms: say what takes it.
- In the report:
  - what the skills did not say or said wrongly (correct them; `game-testing` has not been used before),
  - which mistakes the tests found and which only a look at the pictures would find,
  - what was awkward,
  - what was missing, sorted by how much a real game would need it.

## Left out

Menus, soldier setup, experience, saving, several maps, the old game (592), good graphics, new features beyond small mending.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test small_tactics` and `bin/hidden nsh test --target linux Play.test.tsx`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
