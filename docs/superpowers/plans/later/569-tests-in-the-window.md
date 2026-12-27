# Tests in the window: run, see, go there
<!-- dangle: depends=568 -->

Read first: `AGENTS.md`, `docs/design/testing.md`, `docs/design/game-code.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `docs/design/window.md`, `.agents/skills/nsh-window/SKILL.md`, `src/footer.tsx` (`Problems`), `src/play.tsx`, `ext/strobe-native/src/game.rs`.

## Goal

A person runs the project's tests in Strobe, sees what failed, and with one press is at the line, or at the moment in the game where it went wrong. **No new panel:** the footer's list of problems holds it.

Files: `ext/strobe-native/src/lib.rs`, new `src/tests.rs`; new `src/tests.ts`; `src/footer.tsx`, `src/commands.ts`, `src/play.tsx`, `src/game.ts`; `docs/design/window.md`; new `Tests.test.tsx`.

## In the footer's list

Only when the project has tests, a row at the top of the list that the number of problems opens:

- "49 tests and 4 play scripts" with **Run**; while running "12 of 53" with **Stop**; then "All 53 passed, 2 minutes ago" or "2 of 53 failed, 2 minutes ago" with **Run again**. When a file was changed since: "before your last change", dim.
- Below it what failed, before the problems of `strobe check`: the test's name, and dim under it "expected 68, came 58" and the file with its line.
- The number in the footer counts what failed together with the problems. Nothing pops up; when a run ends while the list is closed, only the number changes.
- **View menu:** Run the tests. No shortcut.
- They run when asked, not by themselves. Before a run everything is saved, as before Play. `check` is left out of it, since the list has that already.

## Going there

| Failed | A press |
|---|---|
| A rule test | opens the file at the line: `openAt` (550) |
| A play script | the **Play** tab plays the script, as fast as it can, up to the step that failed and stands still there, paused. One quiet line over the lower edge: "Step 8: expect hero.health == 70. It is 40", with **Open the script** and **Go on** (from there on by hand) |
| A picture | opens `diff.png`. Under it, in the list's row: **Accept** for this one |
| One seed of `many` | opens the file at the line; the row has **Run this seed** |

`game_start` (551) gets the script and the step in its `from`. The game must be the same as in the test: the same `Input` for each step, the same seed, sound off until it stands still.

## The engine's side

`tests_run(what)`, `tests_stop()`, `tests_state()` with JSON, on a thread of their own through `strobe_code::tests::run`. The window asks twice a second while it runs. The answers are kept in memory for the open project. Leave one processor free, so that the window stays quick.

## Tests

In `Tests.test.tsx`, on a copy of the example with one rule test and one play script that fail:

- Run: the number goes up by 2; both rows have the right words. Mended: all passed.
- Press each: the file at its line; the Play tab stands at the step, and `game_state` has the value the row says.
- Stop during a long run; writing in a document while 300 games run: no key is late.
- A project without tests: the list looks as it did before.
- Pictures at 1500 by 920 and 1000 by 640, through `scripts/hidden.sh`. Look at them.

## Left out

Running at every change, a page of all tests, writing tests by pressing through a game, tests after an agent's turn (740, 750).

## When you are done

- Quick check while working: `nsh check && scripts/hidden.sh nsh test --target linux Tests.test.tsx`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
