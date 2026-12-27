# A small tactics game of our own, to see that it all fits
<!-- dangle: depends=576 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/maps.md`, `docs/design/testing.md`, the template's skills `game-code`, `game-testing`, `maps` and `scenes`.

## Goal

`examples/small-tactics`: a turn-based game on one small isometric map, that can be played in the Play tab and by script. It uses everything the plans before it made, together for the first time. It shows what is missing before a real game is begun (592), and is the pattern an agent looks at.

Everything in it is drawn and written for it, simple shapes, no old game's material. Build it **as a user would**: by the skills, with `strobe test`, without changing the engine. Where the engine is wrong, mend it with a test of its own; where something is missing, note it, and do not build it here.

Files: new `examples/small-tactics/`; new `crates/strobe-cli/tests/small_tactics.rs`; `crates/strobe-core/tests/examples.rs` if every example is listed there; `Play.test.tsx` (one test); `README.md` (one line); small mendings.

## The game

- **Map:** 11 by 11, isometric, 11 kinds of tile that are choices of **one** clip (`set` in the tile set): some can be walked, some cost more, some hide what is behind them; two steps of height; three things that stand on it.
- **Soldier:** one clip per movement (`stand`, `walk`, `shoot`, `fall`, each from the front and from the back), made of the same shared parts (head, body, two arms, two legs, hand), with tweens; two directions are the other two mirrored. Settings `look` (3) and `gun` (4, one of them nothing). A `Soldier` clip holds the movements and shows the right one, so `soldier.gun = "rifle"` holds in all.
- **Effects:** a flash and a puff of smoke with shape tweens, played once, then gone.
- **Table:** `data/guns.csv` with name, range, damage, chance to hit, shots, sound.
- **Two of ours, two enemies.** Press a soldier: blue tiles where they can go (`reach`), red ones on whom they can hit (`sees` and the gun's range). Press a blue tile: they walk there. Press an enemy: they turn, shoot, the flash, a sound; a number flies up and fades; the health bar shrinks; at 0 they fall. A soldier may walk once and shoot once in a turn.
- **Enemy:** walks towards the nearest of ours by the cheapest way until they see them, then shoots. One rule, in `logic/enemy.ts`.
- **Screen:** a button "End turn" with its word as a setting, whose turn it is, health bars, "You won" or "You lost" with a button Again.
- **Rules apart from pictures:** hits, damage and turns in `logic/rules.ts`, which knows no clip, so that experience, more soldiers and saving can come later without rewriting it. The state of a battle is one plain object (map name, soldiers with place, health, gun), never fields spread over clips.

## Tests

- `strobe test` passes, and `strobe check` says nothing. `small_tactics.rs` runs it through `strobe_code::tests::run`.
- **Rule tests** in `logic/rules.test.ts` and `logic/enemy.test.ts`, in the form that Node runs too: every sum of a shot, what may not be done, won and lost, the enemy's choice in four small places, that `guns.csv` and the map are whole. Write each before or with its rule, and see it fail once.
- **200 whole battles** by the computer with `many` (564), the enemy's rule playing both sides: each ends, nobody stands in a wall or on somebody else, health and turns stay within their limits, and a seed played twice is the same. Print how long they take.
- Play scripts in `tests/`: walk to a tile; an enemy behind a wall cannot be hit; a shot at a fixed seed takes the damage of the table; the enemy's turn; a whole battle that is won and one that is lost. Each run twice gives the same.
- In `Play.test.tsx`: press a soldier, a tile, an enemy with a real pointer; pictures of each. Look at them: what is in front, the marks, the text.
- Change the colour of one arm in its clip: a picture shows it in every movement.
- Print the time of a step with everything on the stage, in a release build; over 4 ms: say what takes it.

## In the report

What the skills did not say or said wrongly (correct them; `game-testing` has not been used before), which mistakes the tests found and which only a look at the pictures did, what was awkward, what was missing, sorted by how much a real game would need it.

## Left out

Menus, soldier setup, experience, saving, several maps, the old game (592), good graphics.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test small_tactics`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
