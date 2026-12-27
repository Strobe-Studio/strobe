# strobe play: a game played by a script, without a screen
<!-- dangle: depends=535 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

An agent or a test plays a game as fast as the computer can, presses things by name, checks what happened, and takes pictures. The same script gives the same result every time.

Files: new `crates/strobe-code/src/play.rs`; `crates/strobe-cli/Cargo.toml`, `src/main.rs`, new `tests/play.rs`; `crates/strobe-core/src/project.rs` and `check.rs` (template, the folder `tests/`); a new template skill `game-code` and the template's `AGENTS.md`; `README.md`; `examples/first-bounce/tests/bounce.play.json`.

## The script

```json
{ "scene": "level-1", "data": { "lives": 3 }, "steps": [
  { "wait": 30 },
  { "hold": ["right"], "for": 60 },
  { "press": "playButton" },
  { "press": [640, 360] },
  { "drag": [[100, 100], [400, 100]], "for": 20 },
  { "tap": "space" },
  { "type": "Ada" },
  { "until": "scene == level-2", "most": 600 },
  { "expect": "hero.x > 400" },
  { "say": "hero.x" },
  { "picture": "/tmp/end.png" },
  { "goto": "level-3" } ] }
```

| Step | |
|---|---|
| `wait` | that many steps of the game with nothing held |
| `hold` + `for` | keys |
| `press` | an instance by name, or `dialog.okButton` for one inside; or a place in the scene. Moves the pointer there, down for 2 steps, up. If something else is in the way or it is off: "playButton was not pressed: Panel is in front of it." |
| `tap` | a key, down for 2 steps |
| `until` + `most` | plays on until it is true; not true after `most` (600 when left out) is a failure |
| `expect` | must be true now |
| `say` | puts the value into the answer |
| `picture` | draws what is seen, as `strobe render` does. A path beginning with `/` or beside the script |

A text with a comparison is `<value> <== != < <= > >=> <value>`. Values: numbers, words in quotes or without, `true`, `false`; `scene` (its name), `time`, `step`, `count(Enemy)`; or a path of names from the scene: `hero.x`, `dialog.title.label`, and the user's own fields: `hero.lives`. Read it with a small parser and look the names up; **it is never run as code**. An unknown name is a failure with a hint. Numbers are equal within 0.001.

`line` is the line of the file on which the step begins (`play.rs` keeps it while reading). Unknown fields are errors, with the number of the step: "Step 4 has \"pres\". Did you mean press?"

## The command

`strobe play [folder] --script <file>`, or `--script -` for a script from the pipe, or without one: `strobe play [folder] --scene level-1 --steps 600 [--hold right] [--picture /tmp/a.png]`.

```
level-1, 900 steps, 15.0 seconds of play in 0.4 seconds
  tests/first.play.json:10  step 8  expect hero.x > 400   it is 312.5
Console:
  step 211  library/Coin.ts:9  taken 3
```

- Exit code 0 when all went well, 1 for a failure or an error in the code (a published game would go on; here it stops), 2 when it could not start.
- `--json`: `{ ok, steps, seconds, failed: [{step, line, says}], errors: [{path,line,column,says}], console, said, pictures }`.
- `strobe play [folder] --all` runs every `tests/**/*.play.json`, several at once, and prints one line each and a sum. (566 puts it together with the rest into `strobe test`.)
- `tests/` in a project becomes a known folder: "Play scripts, as `name.play.json`", in `check.rs` and the template's table. `strobe check` reads each one and says what does not fit, without playing.

If `strobe play` means something else by now, keep that under its own option and report it.

## The engine's side

`play.rs`: `pub fn play(project: &Project, script: &Script) -> Report`. Steps the `Game` directly; draws only for `picture`, as `strobe render` does, so `strobe-code` gets the picture through a function that is handed in and needs no graphics card itself. The project is opened with `open` of 550. No sound. The clock is never asked, except to print how long it took and to stop: 60 seconds of real time at most (`--seconds`).

## Tests

- The example's script: the ball is on the ground at step so-and-so.
- The line of a failed step, also when a step goes over several lines.
- Each kind of step; `press` on something covered, off, hidden, gone.
- The same script 20 times, also with 8 at once: the whole report is equal.
- The comparison reader: precedence is not needed, but words with spaces in quotes, negative numbers and rubbish are.
- An error in the code: path, line, exit code 1. A loop without end: 2 seconds, then the same.
- `--json` against a kept text. A picture, looked at.
- Speed: 600 steps of a scene with 100 clips in under 0.3 seconds in a release build. Print it.

## The guides

New skill `crates/strobe-core/template/.agents/skills/game-code/SKILL.md`, at most 150 lines: where files go, one full example of a clip and of a scene, the tables of `game-code.md` in short **with only what works by now** (look into `strobe.js`), `press` and `calls` without code, the rules (no `Date`, no `setTimeout`, multiply by `dt`, no two files that import each other, values over scenes in `logic/`). Then: "After changing code: `strobe check`, then `strobe play --all`. After making a level or a rule: write a play script for it, short, that would fail without it", with the table of steps and one example. A test takes the code blocks out of the skill and runs them. Add the row in the template's `AGENTS.md`, and "Game code: beside its clip or scene, or in logic/". Later plans add their part to this skill.

## Left out

Seeds (545), sounds in the answer (536), gamepads, saved values and the tool for agents over MCP (567), types (530). Recording a script from playing by hand, finding a way by itself (990), comparing pictures, playing in a browser.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test play`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
