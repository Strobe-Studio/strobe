# Kept pictures: what must not move
<!-- dangle: depends=567 -->

Read first: `AGENTS.md`, `docs/design/testing.md`, `docs/design/game-code.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `crates/strobe-code/src/tests.rs` (566), `play.rs` (565), `crates/strobe-export/src/camera.rs`.

## Goal

A picture of a frame, or of a moment in a play script, is kept in the project. `strobe test` draws it again, compares, and shows the difference. A deliberate change is accepted by one command that names it, never by itself.

Files: `crates/strobe-code/src/play.rs`, `src/tests.rs`, new `src/pictures.rs`; `crates/strobe-cli/src/main.rs`, `tests/testing.rs`; `crates/strobe-core/src/check.rs`; the template's skill `game-testing`.

## Saying which

- In a play script: the step `{ "keep": "battle-start" }`, with `"area": [0, 0, 640, 200]` for a part of it.
- For frames without a game: `tests/frames.keep.json`, `[{ "name": "title", "scene": "title", "frame": 24 }]`; `"clip": "Soldier"` with `"set"` in place of `scene`.

The picture is `tests/pictures/battle-start.png`, 640 wide unless `"width"` says otherwise. A name stands once in the whole project. These belong into version control. `strobe check`: a kept picture that nothing names; two with one name.

## Comparing

- Another size is a difference.
- Two graphics cards draw edges a little differently. A point differs when no point within 1 pixel of it in the other picture is within 12 of 255 in every channel, looked at both ways. The pictures differ when more than 0.05 % of the points do, or 12 points that touch. `"tolerance": 0.5` in percent for one picture.
- Measure on a real difference and on two drawings of the same scene at two places a third of a pixel apart, and correct the numbers if they are wrong. Write down what you measured.

What comes out goes to `.strobe/tests/` (not for version control): `battle-start.now.png` and `battle-start.diff.png`: before, now, and the present picture in grey with what differs in red, side by side.

```
Pictures: 6, 1 differs
  battle-start  2.1 % differs, most of it at 410, 220   .strobe/tests/battle-start.diff.png
  tests/battle.play.json:9
  Meant to be so? Look at it, then: strobe test --accept battle-start
```

## Accepting

`strobe test --accept battle-start [more names]` draws these anew, writes them, and says for each what it replaced. Without a name it accepts nothing and lists what differs; there is no word for "all". A picture that is not there yet is a thing to mend: "battle-start has no kept picture yet", with `.now.png` to look at. `--accept` runs only what is needed for the names, and refuses when that script fails before its picture.

Without a graphics card: "6 pictures were not compared: no graphics card", and the exit code is 1. `--only` gets `pictures`, so one can leave them out on purpose.

## The skill

When a picture is worth keeping: a screen whose places are settled, a movement that must not change with a shared part, a mistake in drawing that was mended. Not: things that change every day, or moving water. Few and small. **Before accepting:** open the difference, say in the report what changed and why it was meant. When it was not meant, mend the game.

## Tests

- The same picture; one shape moved by 1 and by 3 pixels; a colour a little and much different; an edge moved by a third of a pixel; another size; an area; a thin line gone.
- Accept one of two; without a name; an unknown name; not there yet.
- The same moment of a play script 10 times gives the same picture. Look at one `diff.png`.

## Left out

Comparing videos and sounds, seeing pictures in the window (569 opens them), judging whether something looks good.

## When you are done

- Quick check while working: `cargo test -q -p strobe-code -p strobe-cli --test testing`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
