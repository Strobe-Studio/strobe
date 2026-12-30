# Small tactics: map, art and table
<!-- dangle: depends=594 -->

Read first: `AGENTS.md`, `docs/design/maps.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`, and the template's skills `game-code`, `game-testing`, `maps` and `scenes`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

This is part 1 of the old plan 591. Rules and battles are 595. The screen, window test and report are 596. Do not build them here.

## Goal

Start `examples/small-tactics`, a turn-based game on one small isometric map. This part makes the map, the drawn clips, the effects and `data/guns.csv`. Build it **as a user would**, by the skills, with `strobe test`, without changing the engine. Where the engine is wrong, mend it with a test of its own; where something is missing, note it and do not build it here.

Everything in it is drawn and written for it: simple shapes, no old game's material.

## Files

- new `examples/small-tactics/` (map, tile set, clips, `data/guns.csv`)
- new `crates/strobe-cli/tests/small_tactics.rs` (starts with project loading and `strobe check`)
- `crates/strobe-core/tests/examples.rs` if every example is listed there
- `README.md` (one line naming the example)
- small engine mendings only if a test proves a bug

## What this part makes

- **Map:** 11 by 11, isometric, 11 kinds of tile that are choices of **one** clip (`set` in the tile set): some can be walked, some cost more, some hide what is behind them; two steps of height; three things that stand on it.
- **Soldier:** one clip per movement (`stand`, `walk`, `shoot`, `fall`, each from the front and from the back), made of the same shared parts (head, body, two arms, two legs, hand), with tweens. The other two directions are the other two mirrored. Settings `look` (3) and `gun` (4, one of them nothing). A `Soldier` clip holds the movements and shows the right one, so `soldier.gun = "rifle"` holds in all.
- **Effects:** a flash and a puff of smoke with shape tweens, played once, then gone.
- **Table:** `data/guns.csv` with name, range, damage, chance to hit, shots, sound.
- **Two of ours, two enemies** are placed on the map as objects/places using the formats that are already in the project (922). Plan 942 (kinds) is not landed yet: use the plain object fields 922 uses. Do not invent new format fields here.

## Tests

- `strobe check` says nothing on `examples/small-tactics`.
- `crates/strobe-cli/tests/small_tactics.rs` loads the project and already runs its check through `strobe_code::tests::run` when that is available. It will be extended by 595 and 596.
- `crates/strobe-core/tests/examples.rs` still passes if examples are listed there.
- Change the colour of one arm in its clip and render a picture that shows it in every movement; save the picture for a person.

## Left out

Rules and enemy AI (595), screen buttons, health bars, win/lose text, Play.test, battle simulations, play scripts (595–596), menus, soldier setup, experience, saving, several maps, the old game (592), good graphics.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test small_tactics`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
