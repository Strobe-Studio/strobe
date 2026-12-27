# Play the shots as a rough film
<!-- dangle: depends=280 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

On a board, Play shows one shot after the other in full size with its sounds, and the same film can be rendered. It carries out "Play the shots" in `docs/design/text-and-boards.md`.

Files: `crates/strobe-player/src/board.rs`; `ext/strobe-native/src/stage.rs`, `lib.rs`; `crates/strobe-core/src/editor.rs` (`paint`); `crates/strobe-cli/src/render.rs`; `src/studio.ts`, `src/board.tsx`, `src/commands.ts`, `src/top.tsx`, new `Film.test.tsx`.

## The film: board.rs

```rust
pub struct Film { pub shots: Vec<Cut>, pub length: u32, pub fps: f32 }
pub struct Cut { pub id: String, pub start: u32 /* frame of the film, from 1 */, pub length: u32, pub scene: Scene /* from cut() */ }
pub fn film(board: &Scene, from: Option<&str>) -> Film
impl Film { pub fn at(&self, frame: u32) -> (&Cut, u32 /* frame in the shot, from 1 */) }
/// The film's sounds as a scene's audio, for the speaker and for rendering.
pub fn audio(film: &Film) -> Vec<Sound>
```

- Only frames of kind `shot`, guesses too, in the order of the list. A length is rounded to whole frames, at least 1. Lengths are added up before rounding, so 100 shots of 0.3 seconds do not drift.
- A shot's `Scene` has the board's `fps`. A clip in it starts at its first frame when the shot starts, with `Clock { frame, passed: frame - 1 }` as in any scene. So a walking character walks in the shot.
- What sticks out of the frame is cut off. All shots are shown in the board's `size`: a frame with other proportions is fitted in and the rest is black.
- A sound starts at the shot's start plus its `at`, and **plays on over the next cuts** until it ends or the film does.

## In the window

- The button **Play the shots** at the top right of the page, and Space. It plays from the chosen shot, or from the first. With nothing but screens on the board the button is off, with the hint "There are no shots yet. A frame becomes one in Properties."
- The page gives way to the film in the same place: the picture fitted with 24 points around it on `#17181c`. No new window, no tab.
- At the bottom a thin line with one part per shot, as wide as its share of the time; the one that plays is yellow, and pressing one goes there. Above it at the left the shot's number and name; at the right "4.2 of 24.0 s". Below the picture its note, as captions are shown.
- Space or Escape goes back to the board, as it was, **with the shot that was playing chosen** and in view. Left and Right go to the previous and next shot while it plays.
- At the end it goes back to the board too.
- The Play button in the top row does the same when a board is in front.
- Nothing can be edited while it plays.

`stage.rs`: with a board open and `playing`, build the `Film` once when it starts, and draw `at(frame)` like a scene, with the art of the board's own library. `frame` events carry the film's frame. `Studio.sound(frame)` gives the speaker a scene with `audio(film)` and the board's `fps`.

Command to the state: `film: { length, fps, shots: [{id, name, note, start, length}] }` while playing, not otherwise.

## Rendering

`strobe render boards/story.board.json --out story.mp4` gives the film with sound, by the same path as scenes: a loop over the frames, and `audio(film)` for the sound part. `--out story.png` stays the picture of the board (260), so the end decides. `--from shot-2` and `--to shot-4` choose a part.

## Tests

- `film`: order, lengths, 100 shots of 0.3 s at 24 make 720 frames; a board with no shots; starting from a shot.
- `audio`: the bounce of `shot-2` after a shot of 2 seconds at 24 with `"at":0.1` is on frame 51 (48 + 1 + 2).
- A shot whose clip has 12 frames a second shows the right frame of it in the shot's middle, whatever came before.
- `strobe render` of a small board, 2 shots: the number of frames and the length of the sound (ffprobe, the way the other render tests do it), and pictures on both sides of the cut.
- Window (`Film.test.tsx`): a board with three shots; press the button, picture; wait for the second, picture; Escape, the second is chosen; Space plays from there. With `STROBE_MUTE=1` as always.

Put the test boards in the tests themselves. Do not change `examples/first-bounce`.

## The guide for agents

In the `boards` skill: "To see it as a film: `strobe render boards/story.board.json --out /tmp/story.mp4`, or look at single shots with `--pictures`."

## Left out

Blending from one shot to the next, camera moves in a shot, recording a voice over it (330 records to a file), a timeline for boards, trying screens.

## When you are done

- Quick check while working: `cargo test -q` and `scripts/hidden.sh nsh test --target linux Film.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
