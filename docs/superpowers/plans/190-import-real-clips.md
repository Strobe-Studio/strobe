# Old Flash files become real clips
<!-- dangle: depends=185 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`strobe import-swf` keeps what a SWF is made of: its sprites become clips in the library, buttons become clips with `up`, `over` and `down`, masks become mask layers. Today `crates/strobe-cli/src/flash.rs` flattens everything into the scene. It carries out the import part of "Library" in `docs/plan.md` and is the proof of this whole step with a real, large file.

Files: `crates/strobe-cli/src/flash.rs` (split it: `flash.rs` for reading, new `flash/clips.rs` for what is new here), `crates/strobe-cli/src/main.rs`, `crates/strobe-cli/tests/`, `README.md` if it describes the import. Nothing in the player, the editor or the window: when something is missing there, write it in your report instead of adding it.

Read all of `flash.rs` first. Today: `play()` runs a timeline and gives what stands on it for each frame, `Movie::open` goes into sprites and gives flat `Leaf`s, `Movie::shape` takes a matrix apart, `keys()` finds tweens, and notes tell what was left out.

## What becomes what

| In the SWF | In Strobe |
|---|---|
| Sprite with one frame, used once | a `group` (030) |
| Sprite with one frame, used more often | a clip, `length` 1 |
| Sprite with more frames | a clip with its own layers, keys and tweens |
| Button | a clip with labels `up` at 1, `over` at 2, `down` at 3, one frame each. A state that is missing takes the one before it. The hit area is left out, with a note |
| Clip depth (a mask) | a folder with a `mask` layer and the layers it covers (180) |
| Blend mode of a placement | `blend` on the instance |
| Colour change of a placement | `opacity` when it is only alpha, otherwise `tone` |
| Placement by a frame's ratio of a morph shape | as today |

- **Names:** the symbol's exported name or class when there is one, without its package; the instance's own name if all instances share it; otherwise "Sprite 12", "Button 7" with the number from the SWF. Through `clip_path`'s rules (090); two the same get " 2".
- **Playing:** Flash sprites run on by themselves from the frame they were placed on, which is Strobe's default, so `play` is left out. A sprite whose first frame has a `stop()` is placed with `"play":"hold"`. A `stop()` on the last frame gives `"once":true`. Read this from the actions only when they are exactly that (ActionScript 2 `Stop`; for ActionScript 3 leave it and note it).
- **Size:** the clip's `size` is the bounds of all its frames together; its shapes and the instances' boxes move to fit. The sprite's own zero point becomes the instance's `pivot` when it lies in the box, otherwise the pivot is left out. Check with a turned instance.
- **Scale:** `FINER` and the scene's width stay as they are, for clips too, so no rounding shows.
- **The same instance** in following frames keeps its id (as `keys()` does today for leaves), so tweens of instances work. When a sprite is replaced at the same depth, that is a new id.
- Captions, sounds and music come out as they do today. Text in sprites stays as it is drawn now.
- `--flat` keeps the old way, for files where the new one goes wrong.

Frame labels in sprites and in the main timeline become `labels` in clips.

## Checking it

Use the owner's old game, if it is there: the project in `~/Projects/ultimate-showdown`. **Never write in that folder.** Find the SWF it was made from (its notes or its `README` say), and import to a folder in the system's temporary directory. When it is not on this machine, use only the small files of the tests, and say so.

1. Render frames 1, 100, 200 and so on with the old way (`--flat`) and the new way at 640 wide. Compare each pair with a small script (mean difference for each channel). Pairs that differ by more than 1 in 255 must be looked at. The new one may be better, for masks and blends. List what you find in your report.
2. The size of all files together, before and after; the time to open the scene; the time for each frame from the time `strobe render` takes for a few hundred frames (there is no `strobe play`). The new way must not be slower by more than a quarter. If it is, find out where with `perf` and report it; likely places are walking all keys for `since` in each instance, and a layer (`push`) for each instance that is a little see-through.
3. `strobe check` says nothing about the new project.

## Tests

The SWF tests in the crate build small movies in code with the `swf` crate; do the same:

- A sprite used twice gives one clip file and two instances with the right boxes. A sprite in a sprite.
- A turned and mirrored instance: its corners are where the flat way puts them, within 0.1.
- A moving sprite gives one tween of an instance, not one for each part.
- A mask gives a folder; a picture of it matches a hand written scene.
- A button's three labels. A stopped sprite holds.
- Two symbols called "ball" and "Ball".
- `--flat` gives the same files as before this plan.

## Left out

ActionScript, .fla files, filters, real text, button sounds, hit areas.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
