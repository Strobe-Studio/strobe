# Clip files, and showing them in a scene
<!-- dangle: depends=040 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A clip is a drawing with its own size, layers and timeline, saved in `library/`. A scene places instances of it. This plan does the file, the instance and playing it, in the player and in `strobe render`. Making and editing clips comes in 090. It carries out "One thing: the clip" in `docs/design/library.md`.

Files: `crates/strobe-player/src/format.rs`, new `play.rs`, `tween.rs`, `paint.rs`, `art.rs` (`Library`), `lib.rs`; `crates/strobe-core/src/project.rs`, `editor.rs` (reading files, hits), `check.rs`; `ext/strobe-native/src/stage.rs`; `src/studio.ts`, `src/tabs.ts`, `src/icons.tsx` and the few places in `src/` that ask for `"scene"`; `docs/design/window.md`; the template's `AGENTS.md` (file names) and its `scenes` and `project-layout` skills.

## The clip file

`library/Ball.clip.json` has the same shape as a scene and is read by the same `Scene::parse`:

```json
{
"strobe": 1, "name": "Ball", "size": [120, 120], "fps": 12, "length": 6,
"labels": [{"at":1,"name":"idle"},{"at":4,"name":"squash"}],
"layers": [
{"id": "layer-1", "name": "Body", "keys": [
  {"at": 1, "shapes": [
    {"id":"body","kind":"ellipse","x":0,"y":0,"w":120,"h":120,"fill":"#ef4444"}]},
  {"at": 4, "shapes": [
    {"id":"body","kind":"ellipse","x":-10,"y":30,"w":140,"h":90,"fill":"#ef4444"}]}]}
]}
```

- `background` may now be left out (`#[serde(default, skip_serializing_if = "String::is_empty")]`): the file is see-through. Clips leave it out; new scenes still get `#ffffff`. A scene without one is drawn on white by `strobe render` (`Camera` in `strobe-export` does this already).
- `labels` is new on `Scene`: `[{ "at": frame, "name": text }]`, sorted by frame on reading, names unique, frames from 1 to `length`. Works in scenes too.
- Shapes may stick out of `size`. A clip does not cut off what is outside it.

## The instance

```json
{"id":"shape-7","kind":"clip","src":"library/Ball.clip.json","name":"ball","x":500,"y":140,"w":120,"h":120}
{"id":"mouth","kind":"clip","src":"library/Mouth.clip.json","x":40,"y":80,"w":60,"h":30,"play":"hold","first":3}
{"id":"walk","kind":"clip","src":"library/Walk.clip.json","x":0,"y":0,"w":200,"h":300,"play":"follow","first":5,"once":true}
```

| Field | Meaning |
|---|---|
| `src` | The clip's file. Must end in `.clip.json`. |
| `play` | Left out: `own`, it plays by itself from the moment it appears. `follow`: it counts from the drawn frame (key) it sits on. `hold`: it shows one frame. |
| `first` | The clip's frame to start from, or to hold. Left out: 1. A frame past the end shows the last one. |
| `once` | Stops on the last frame. Left out: repeats. |

The box shows the clip's whole `size`, stretched like `art`: `placing(clip.size)`. `rot`, `skew`, `flip`, `pivot`, `opacity`, `blend`, `tint`, `tinted` and `tone` work on the whole instance. `fill`, `stroke`, `points` and `inside` are errors. `VERSION` stays 1.

**Tween:** the same id and `src` mix place, size, turn and colours; `play`, `first` and `once` come from the first key. With different `src` (a swapped clip) the first stays until the next key but keeps moving. An instance never morphs into something else; a left-over one fades (`pair` in `tween.rs` treats it like a group).

## Which frame a clip shows: play.rs

```rust
/// Where a timeline is. `passed` counts frames since it began and does not start again when it repeats.
#[derive(Clone, Copy)]
pub struct Now { pub frame: u32, pub passed: u32, pub fps: f32 }

/// The clock inside an instance. `key` is the index of the key the holder's layer shows.
pub fn inside(s: &Shape, clip: &Scene, layer: Option<(&Layer, usize)>, now: Now) -> Now
```

`Now` is not the `Clock` in `clock.rs`, which measures the time while a scene plays; leave that one as it is.

1. Age in the holder's frames: `follow`: `now.frame - key.at`. `own`: `now.frame - since`, where `since` is the frame of the first key in the unbroken row of keys, going back from `key`, that hold a shape with this id and `src` (use `format::find`, it may be in a group). When `since` is 1 and the last key also has it, the instance outlives the holder's repeat, so its age is `now.passed`. `hold`, or no layer: 0.
2. Frames in the clip: `floor(age * clip.fps / now.fps + 0.001)` in `f64`. So a clip of 12 frames a second in a scene of 24 shows each frame twice, and nothing has to match.
3. The part that plays: normally 1 to `length`. A clip with a label called `up` is a button: it plays from `up` to the frame before the next label (or the end), so a button at rest shows `up`. `pub fn part(clip: &Scene, label: &str) -> Option<RangeInclusive<u32>>` gives such a range, for later steps.
4. Start at `first` inside that part, add the frames, and repeat within the part, or stop at its end with `once`.

Everything is worked out from the frame number, so scrubbing, playing and rendering agree. A clock that runs while the scene stands still comes with game code.

## Drawing

`Library` gets `pub clips: HashMap<String, Arc<Scene>>`. `Painter::scene(scene, frame, library)` keeps its signature and starts with `Now { frame, passed: frame - 1, fps: scene.fps }`. The window plays in rounds, so it needs a second way in that takes `passed`: `round * length + frame - 1`, with the `round` that `clock.rs` counts and `stage.rs` has. `Now`, the layer and the key travel down through groups. For `Kind::Clip`:

- Not found, or 32 levels deep: draw nothing.
- Partly see-through or with a blend mode: `push` / `pop` around it. When it holds a single shape with only a fill, multiply the opacity through instead, which looks the same and is much cheaper.
- Set the view to `placing(clip.size).then(view)`, combine the tone, draw the clip's visible layers at `inside(...)`'s frame, back to front, and restore.

## Reading files

`Scene::clips()` gives the `src` of every instance at every depth and key. Reading a scene's library now goes on into clips: their art, their pictures, their clips. Do it in one function in `project.rs`, used by the editor and the command line, with a list of the clips being read. A clip that is in that list is a loop: leave it out and say "library/Ball.clip.json is inside itself". `read_art` in `editor.rs` keeps its stamps, for clip files too, and forgets files that are no longer used.

- `kind()` in `project.rs`: `.clip.json` is `"clip"`. Add `"clip"` to `Kind` in `src/studio.ts` and to the table in `docs/design/window.md` ("clip | library/*.clip.json | tools, stage, timeline"). For now the window opens one the same way as a scene: give `src/studio.ts` (`tabs.ts` imports it, never the other way) one function that says whether a kind is a drawing (scene or clip) and use it where `src/` asks for `"scene"` (`tabs.ts`, `studio.ts`, `panes.tsx`, `files.tsx`, `footer.tsx`, `finder.tsx`). `nameOf` takes `.clip.json` off too. The first scene a new project opens, and the one Play falls back to, stay scenes.
- `strobe check`: clips are checked like scenes; an instance's missing file and a loop are reported; `misplaced` says clips belong in `library/`.
- `Scene::parse`'s messages say "scene file"; make them fit both.

Hitting an instance with the pointer: take the point back through `placing(clip.size)` and test the shapes shown on its current frame, front to back.

## Tests

- `play.rs`, as a table: own, follow, hold, `first`, `once`, 12 in 24 frames a second, an instance that starts on frame 10, one that is on every key and goes on when the scene repeats, and a clip with labels `up` 1, `over` 3, `down` 5, which shows only 1 and 2.
- An instance with the same id in three keys does not start again at each; with `follow` it does.
- `tween.rs`: a swapped `src` keeps the first and moves.
- Round trips of the clip and of the three instances. Old scenes save byte for byte the same.
- `strobe-core`: a clip in a clip loads both; Ball holding Ball gives the message and does not hang; changing the clip on disk is picked up by `back()`.
- `strobe-gpu/tests/picture.rs`: a clip with two overlapping squares at opacity 0.5 has one even colour.
- Render a scene with three balls, one stretched, one turned, one half see-through, and look at it.

## The guide for agents

In the `scenes` skill, a part "Clips" with the file and the instances above, and when to use one: anything used twice, or that moves inside itself. Remove "nested clips" from what does not exist. In `project-layout`: clips go in `library/<Name>.clip.json`, named as people say it, with a capital. The template's `AGENTS.md` wants file names in small letters with dashes; name clips there as the exception. `examples/first-bounce` holds the same guides: run the tests once with `STROBE_TIDY=1`.

## Left out

Settings (060), commands (090), the Library tab (100), sounds inside clips (only the scene's own `audio` plays), buttons that react, code.

## When you are done

- Quick check while working: `cargo test -q`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
