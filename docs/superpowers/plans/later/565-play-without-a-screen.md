# strobe play: a game played by a script, without a screen
<!-- dangle: depends=560 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

An agent or a test plays a game as fast as the computer can, presses things by name, checks what happened, and takes pictures. The same script gives the same result every time.

Files: new `crates/strobe-code/src/play.rs`; `crates/strobe-code/src/live.rs` (new here if 550 has not made it: a project as `strobe_game::Files`); `crates/strobe-cli/src/main.rs`, `src/tools.rs`, new `tests/play.rs`; the template's `check-your-work` and `game-code` skills; `README.md`; `examples/first-bounce/tests/bounce.play.json`.

## The script

```json
{ "scene": "level-1", "data": { "lives": 3 }, "seed": 7, "saves": { "progress": { "level": 2 } }, "steps": [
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
| `hold` + `for` | keys; also `pad:a` for the first gamepad, `pad:left` for its stick |
| `press` | an instance by name, or `dialog.okButton` for one inside; or a place in the scene. Moves the pointer there, down for 2 steps, up. If something else is in the way or it is off: "playButton was not pressed: Panel is in front of it." |
| `tap` | a key, down for 2 steps |
| `until` + `most` | plays on until it is true; not true after `most` (600 when left out) is a failure |
| `expect` | must be true now |
| `say` | puts the value into the answer |
| `picture` | draws what is seen, as `strobe render` does. A path beginning with `/` or beside the script |

A text with a comparison is `<value> <== != < <= > >=> <value>`. Values: numbers, words in quotes or without, `true`, `false`; `scene` (its name), `time`, `step`, `count(Enemy)`; or a path of names from the scene: `hero.x`, `dialog.title.label`, and the user's own fields: `hero.lives`. Read it with a small parser and look the names up; **it is never run as code**. An unknown name is a failure with a hint. Numbers are equal within 0.001.

Unknown fields are errors, with the number of the step: "Step 4 has \"pres\". Did you mean press?"

## The command

`strobe play [folder] --script <file>`, or `--script -` for a script from the pipe, or without one: `strobe play [folder] --scene level-1 --steps 600 [--hold right] [--picture /tmp/a.png]`.

```
level-1, 900 steps, 15.0 seconds of play in 0.4 seconds
  step 8  expect hero.x > 400   it is 312.5
Console:
  step 211  library/Coin.ts:9  taken 3
Sounds: step 31 bounce, step 62 bounce
```

- Exit code 0 when all went well, 1 for a failure or an error in the code (a published game would go on; here it stops), 2 when it could not start.
- `--json`: `{ ok, steps, seconds, failed: [{step, says}], errors: [{path,line,column,says}], console, sounds, said, pictures }`.
- `strobe play [folder] --all` runs every `tests/**/*.play.json`, several at once, and prints one line each and a sum. `strobe check --play` does it too, so one command checks everything.
- `--seed` wins over the script's. `--watch` is left out.
- `tests/` in a project becomes a known folder: "Play scripts, as `name.play.json`", in `check.rs` and the template's table. `strobe check` reads each one and says what does not fit, without playing.

If `strobe play` means something else by now, keep that under its own option and report it.

Agents reach it over MCP as well: add `play` to the list in `crates/strobe-cli/src/tools.rs` (700), with the script as its input and pictures as pictures.

## The engine's side

`play.rs`: `pub fn play(project: &Project, script: &Script) -> Report`. Steps the `Game` directly; draws only for `picture`, with `strobe-gpu` as `render.rs` does, so `strobe-code` gets the picture through a function that is handed in and needs no graphics card itself. Saves are in memory, from `saves`. No sound. The clock is never asked, except to print how long it took and to stop: 60 seconds of real time at most (`--seconds`).

## Tests

- The example's script: the ball is on the ground at step so-and-so.
- Each kind of step; `press` on something covered, off, hidden, gone.
- The same script 20 times, also with 8 at once: the whole report is equal.
- The comparison reader: precedence is not needed, but words with spaces in quotes, negative numbers and rubbish are.
- An error in the code: path, line, exit code 1. A loop without end: 2 seconds, then the same.
- `--json` against a kept text. A picture, looked at.
- Speed: 600 steps of a scene with 100 clips in under 0.3 seconds in a release build. Print it.

## The guides

`check-your-work`: "After changing code: `strobe check`, then `strobe play --all`. After making a level or a rule: write a play script for it, short, that would fail without it." With the table and one example.

## Left out

Recording a script from playing by hand, finding a way by itself (990), comparing pictures, playing in a browser.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test play`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
