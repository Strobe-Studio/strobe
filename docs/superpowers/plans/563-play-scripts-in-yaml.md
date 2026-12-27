# Play scripts in YAML
<!-- dangle: depends=566,062 -->

Read first: `AGENTS.md`, `docs/design/settings.md` ("YAML files that are part of the work"), `docs/design/game-code.md` ("Playing without a screen"), `crates/strobe-core/src/script.rs` and `yaml.rs`, `crates/strobe-cli/tests/play.rs`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`tests/level-1.play.yaml` in place of `.play.json`, so that a small agent writes one without counting brackets. Nothing about the steps changes.

```yaml
scene: level-1
data: {lives: 3}
steps:
  - wait: 30
  - hold: [right]
    for: 60
  - press: playButton
  - press: [640, 360]
  - until: scene == level-2
    most: 600
  - expect: hero.x > 400
  - picture: /tmp/end.png
```

Files: `crates/strobe-core/src/script.rs`, `check.rs`, `project.rs`; `crates/strobe-cli/src/main.rs` (words of the help), `tests/play.rs` and the tests of 566 that write scripts; `examples/first-bounce/tests/bounce.play.yaml` (made from the `.json`, which goes); the template's `AGENTS.md`, `game-code`, `project-layout` and their copies in the example; `README.md`, `docs/design/game-code.md`, `testing.md`.

## What to do

- `Script` is read from the `Value` of `yaml::read`, with the line of each step from `yaml::line`. The reader of our own for lines in JSON goes. All messages stay as they are, with the same lines: a step begins on the line of its dash.
- `END` becomes `.play.yaml`. A script from the pipe (`--script -`) and one given by its path may be JSON too, since JSON is YAML; agents outside write that.
- **Old names:** `tests/**/*.play.json` are still found and played, by `--all` and by `strobe test`. `strobe check` says once: "tests/a.play.json: play scripts are YAML now. strobe to-yaml changes them over." That command is there for scenes (057); it learns play scripts here: it writes `a.play.yaml`, compares both when read, and removes the old one only when they are the same.
- Common slips get their own sentence: `- press playButton` without a colon ("Step 3 needs a colon: press: playButton"); `for` on the level of the dash; a tab.

## Tests

- Every test of `play.rs` and 566 with scripts in YAML; one stays in JSON for the old name, one for the pipe.
- The table of steps in the skill `game-code`, each read by a test.
- `strobe to-yaml` on the example's old script and on one with every step there is.
- The slips above.

## Left out

New steps (567), recording a game.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test play`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
