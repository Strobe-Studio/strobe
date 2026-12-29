# Small tactics: rules, enemy and battles
<!-- dangle: depends=591 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/maps.md`, `docs/design/testing.md`, the template's skills `game-code`, `game-testing`, `maps` and `scenes`, and plans 545, 563, 564, 566, 570, 572 in `done/`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

This is part 2 of the old plan 591. Map, art and table are 591. Screen and window test are 596. Do not build them here.

## Goal

Add the battle rules, the enemy rule and scripted checks to `examples/small-tactics`, kept apart from the pictures so more soldiers, experience and saving can come later.

Build it **as a user would**, by the skills, with `strobe test`, without changing the engine. Where the engine is wrong, mend it with a test of its own; where something is missing, note it and do not build it here.

## Files

- `examples/small-tactics/logic/rules.ts` — hits, damage and turns; knows no clip
- `examples/small-tactics/logic/enemy.ts` — the enemy rule
- `examples/small-tactics/logic/rules.test.ts` and `logic/enemy.test.ts` — Node-compatible rule tests
- `examples/small-tactics/tests/*.play.yaml` — play scripts
- `crates/strobe-cli/tests/small_tactics.rs` — extend to run `strobe_code::tests::run`

## What this part makes

- **State:** the state of a battle is one plain object: map name, soldiers with place, health, gun. Never fields spread over clips.
- **Rules:** hits, damage and turns live in `logic/rules.ts`. It knows no clip. A soldier may walk once and shoot once in a turn.
- **Enemy:** walks towards the nearest of ours by the cheapest way until it sees them, then shoots. That is one rule in `logic/enemy.ts`.
- **Sight and range:** use the map code (572) and the range in `data/guns.csv`. A soldier behind a wall cannot be hit.

## Tests

- `strobe test` passes on the example and `strobe check` says nothing. `small_tactics.rs` runs it through `strobe_code::tests::run`.
- **Rule tests** in `logic/rules.test.ts` and `logic/enemy.test.ts`, in the form that Node runs too: every sum of a shot, what may not be done, won and lost, the enemy's choice in four small places, that `guns.csv` and the map are whole. Write each before or with its rule, and see it fail once.
- **200 whole battles** by the computer with `many` (564), the enemy's rule playing both sides: each ends, nobody stands in a wall or on somebody else's cell, health and turns stay within their limits, and a seed played twice is the same. Print how long they take.
- **Play scripts** in `tests/`: walk to a tile; an enemy behind a wall cannot be hit; a shot at a fixed seed takes the damage of the table; the enemy's turn; a whole battle that is won and one that is lost. Each run twice gives the same.

## Left out

Screen buttons, health bars, win/lose text, Play.test and pictures (596), menus, soldier setup, experience, saving, several maps, good graphics, changing the engine for new features.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test small_tactics`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
