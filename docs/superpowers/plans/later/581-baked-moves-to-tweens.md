# Baked movements become a few keys again
<!-- dangle: depends=583 -->

Read first: `AGENTS.md`, `docs/design/library.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `play`, `shape`, `flows`, `on_the_way` and `keys` in `crates/strobe-cli/src/flash.rs` (190 may have moved them), `tween.rs` of `strobe-player`, and plan 584.

## Goal

A `.swf` has no tweens: every frame places every part again. This plan turns that back into few keys with tweens, so that a person can change a walk by moving four keys instead of fifteen. Effects keep their shape tweens, colour changes and fading as real tweens.

Where there is an older `.fla`, 577 has taken the maker's own keys from it already, and those stay as they are. This plan is for everything else: no `.fla`, clips and layers where the two do not agree, and Flash CS4's own kind of tween. So `track` must be usable for one layer or one stretch between two given keys.

Files: new `crates/strobe-cli/src/flash/moves.rs`; `flash/clips.rs` (calls it); new `crates/strobe-cli/tests/moves.rs`.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## What is there, and what it lacks

`keys()` finds even moves already. It was written for a film whose sprites were opened up. For a game's clips:

- It looks at **all shapes of a depth at once**. One part that jumps breaks the tween of the others. In a clip each depth is one instance, so work on one **track** at a time: one depth, one character, one id, from the frame it is placed to the frame it goes.
- It stops at the first length that does not fit. Rounding in the `.swf` often spoils one length and not the next.
- Its limits are absolute and for a scene 1,280 wide.
- It knows only even moves; `Ease` has `In`, `Out` and `Smooth` too.
- `on_the_way` refuses a colour change that begins at no colour at all, since `tone` is then missing. `between` treats that as plain; so must this.

Without `--game`, `keys()` stays in use and gives the same files as before.

## Way: moves.rs

`pub fn track(frames: &[Shape]) -> Vec<Key>`, for one track:

1. Turns go on from the frame before, as `keys()` does it, so nothing spins back the long way.
2. **Cut** where nothing lies between: `flip` changes, another character, a jump. A jump is a step more than 4 times as long as the ones before and after it, and more than 10 units. Never tween across a cut: the key before it holds.
3. Between two cuts find the **fewest keys** such that the player's own `between`, with one of the four eases, gives every frame within the tolerance. Up to 300 frames exactly (from the back, for each frame the fewest keys to the end); longer ones by the longest step that fits, looking 3 lengths past the first that does not. Among equal answers: `Linear` before the others, then the smallest error.
4. Standing still is one key without a tween.
5. A key is written only for a layer that needs it. The other layers do not get one.

**Tolerance,** measured where the eye sees it: each of the four **corners** of the part's box at most 0.5 pixels from where the `.swf` has it, 0.25 for parts smaller than 20 pixels; opacity and colours within 0.01; `mix` within 0.004. `--tolerance 0.2` changes the first.

**Turning around the right point.** The pivot is the symbol's zero point (584). If that needs many keys, the part may turn around another one: look for the point of the part that moves least over the track (least squares over the matrices). If the track then needs a quarter fewer keys or less than that, use it as the `pivot` of this instance in all its keys.

**What to expect:** measured on one real game with this tolerance (turns, sizes and places each by itself, not by corners): 3,900 frames of moving parts became about 990 keys with even tweens, and eases saved only 2 % more. So eases are the last thing to work on.

## Effects

- **Shape tweens** (`DefineMorphShape`): an `art` shape with `to`, and `mix` from `ratio`. The importer makes these today; here they are a track like others, so an explosion of 12 frames is two keys. Different fills at both ends, gradients too, must change in between; look at one.
- **Colour:** `shape` gives `opacity`, `tint` with `tinted`, or `tone`. Within one track use **one** form: if any frame needs `tone`, all have it, plain ones as `[1,1,1,0,0,0]`; if the colour of a `tint` changes, use `tone`. Otherwise a fade falls apart at its ends.
- **Transparency** to 0 and back; a part that is there at opacity 0 keeps its key.
- **Drawn frame by frame** (smoke of 8 drawings): each stays a key, nothing is mixed. Two parts at the same depth one after the other are two ids.
- Blend modes and masks as 190 has them, constant within a track; a change is a cut.
- An effect is one clip: `once` when its last frame stops or takes it away.

## The notes

"Movements: 3,900 frames became 990 keys. 6 parts move in every frame and were kept so." The clips of the last kind are listed with their number of keys, so that a person knows where a movement is hard to edit.

## Tests

**There and back.** A helper takes a movement written with keys, bakes every frame with the player's own `between`, rounds as Flash does (places to a twentieth of a pixel, matrices to 1/65536), writes a `.swf` and imports it:

- A walk of 4 parts with 5 keys in 24 frames: the same number of keys, at the same frames, values within the tolerance.
- 500 made-up movements from a fixed seed: 1 to 6 keys, all four eases, turns over 360 degrees, sizes, slants, fades. **In every frame every corner is within the tolerance**, and there are never more keys than were written. This test says whether the plan is done.
- A rotation around a shoulder far from the zero point: 2 keys, with a pivot within 1 pixel.
- A pause in the middle; a jump; a mirrored key in between; a part that is replaced; a part that shakes at random: a key in each frame, noted.
- 2,000 frames: under a second in a release build.

**Effects:** a morph with an even ratio and one with a pause; a fade from plain to white and out; a flash of colour in one frame stays sudden; eight drawings in a row.

**Shared parts:** two movements that use the same arm name the same clip; 584's count of files does not change.

**Pictures:** frames of three clips, imported with and without this plan, differ by less than 1 in 255 on average. By hand, with a real file: the notes' numbers, less than half as many keys as frames, and look at three movements.

## Left out

Guessing curves in time beyond the four eases, joining layers, keys from a `.fla` (577), paths, changing how the editor shows keys, choices (578).

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test moves`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
