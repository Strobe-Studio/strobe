# The automatic player

<!-- dangle: depends=980 -->

> **Find out first:** how many steps a second the game runs without a screen, and how fast its state can be put back. Measure on the first isometric game. Under 20 times real time, exploring by trying keys is too slow for anything but small rooms; then build only "Walk it" and "Play it again" below, and report the numbers.

Carries out "The automatic player" of `docs/design/directed-animation.md`.

**Goal:** `strobe try levels/hill` says whether a level can be finished, with proof, or where it got stuck.

Read first: `AGENTS.md`, `.agents/skills/verify/SKILL.md`, `docs/design/game-code.md` ("The step", "Playing without a screen"), `crates/strobe-map/src/check.rs` (`reach`), the code behind `strobe play`.

## Three ways, from cheap to costly

1. **Walk it** (maps only, no game code): `strobe_map::reach` from the object `start` to the one named `finish`. Under a tenth of a second. If there is no way even so, say it and stop.
2. **Play it again:** if `tests/play/<level>.play.json` exists, play it. When it still finishes, that is the answer.
3. **Explore:** try keys, below.

## Exploring

- **Moves** come from the game: `try` in `strobe.yaml` (an entry in `SETTINGS`, 062, only for the project) or `"try"` in the scene file, a list such as `[["right"],["right","space"],["left"],[],["press:playButton"]]`. Left out: every key the game's code names (search the text for `keys.down("…")` and `keys.hit("…")`), alone and in pairs with a direction. On a map where the hero walks by pointer: presses on tiles that can be reached, those nearest to something new first.
- Each move is held for 6 to 30 steps.
- **A place** is what tells two states apart: the hero's column and row (or its x and y in squares of 32), the scene, and the values in `games.now` rounded. A game may say better: a method `where()` on the scene that gives any JSON.
- **The search:** keep the shortest way of keys to every place. Choose a place, favouring few visits, nearness to the finish (steps of `reach` on maps, else the straight line) and places found lately; go there; try 8 random moves from it; keep every new place. The choice uses the seed, so the same call gives the same result.
- **Going there:** by a copy of the state if the engine can give one, else by playing the keys again from the start. The game is repeatable, so both are right. `goto` to another scene ends the level.
- Many at once: one game for each processor core but one, sharing the list of places.
- It ends at the finish, after `--seconds` (60), or when 2,000 tries found nothing new.
- **Finished** is: `finished()` on the scene gives true; or the hero touches the object `finish`; or the scene goes to another that is not itself. **The hero** is the instance named `hero` or `player`, or `--hero name`.

A crash or an endless loop on the way is a find too: write down the keys and the error, and go on elsewhere.

## The answer

```
$ strobe try levels/hill
Finished in 41.2 seconds of play, after 18 seconds of trying.
Keys kept in tests/play/hill.play.json

$ strobe try levels/cave
Did not get to the finish within 60 seconds. That does not prove that there is no way.
Got as far as (22, 14), 9 tiles from the finish. 312 of 540 tiles that can be walked were visited.
Two tries ended in an error: library/Bat.ts:31 (tests/play/cave-error-1.play.json)
Picture: /tmp/…/cave.png
```

- The keys found are made shorter first: leave out pieces and play again as long as it still finishes, for at most 10 seconds.
- The picture: the map, or for a level without one the farthest view, with visited places in color from few to many visits, the way to the farthest place as a line, and the finish marked.
- Exit code 0 finished, 1 not, 2 could not start. `--json` for agents; if `tools.rs` exists (067), it is the tool `try` there.
- `--from tests/saves/x.json` starts from a saved game.

## In the window

**Try to finish it** in the Play tab's dots menu. Below the stage a thin line: "Trying… 212 places, 14 tiles from the finish", with Stop. Then the answer with **Watch**, which plays the keys on the stage at 1, 2 or 4 times the speed, and the picture of visited places as a layer over the map that can be switched off.

Files: new `crates/strobe-core/src/try_it.rs` (or in the crate that holds `strobe play`), `crates/strobe-cli/src/main.rs`, `src/play.tsx` or what the Play tab is called, tests, the template's `check-your-work` skill ("after changing a level or a rule: strobe try").

## Tests

Three tiny levels in `crates/strobe-cli/tests/levels/`:

1. A map with a locked gate and a key off the way: found within 20 seconds.
2. The same without the key: not found, exit code 1, and the visited places stop at the gate.
3. A room seen from the side with a jump over a gap that needs a run-up. Write down how long it took.
4. The keys kept for 1 finish it again in `strobe play`, and in a second run with the same seed the answer is the same.
5. A level with an error in one corner: found, and the way to it can be played.
6. One picture each of the answer in the window, with `scripts/hidden.sh`.

## Left out

Learning from many games, judging whether a level is fun or hard, enemies that must be fought cleverly, playing games made elsewhere.

Done when: `scripts/test.sh`
