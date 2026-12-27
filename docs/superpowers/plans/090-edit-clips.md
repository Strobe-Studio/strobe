# Making, swapping and breaking apart clips
<!-- dangle: depends=080 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`strobe-core` can turn a drawing into a clip, place, swap and break apart instances, and refuse loops. The window follows in 100 and 110. It carries out "One thing: the clip" in `docs/design/library.md`.

Files: `crates/strobe-core/src/editor.rs`, new `clips.rs`, `project.rs`, `scenes.rs`, `lib.rs`, new `tests/clips.rs`; `ext/strobe-native/src/lib.rs`, `src/studio.ts` (types and one call).

A clip file opens in the same `Editor` as a scene, since both are a `Scene`. Put the work in `clips.rs` as `impl Editor`.

## Commands

| Command | Does |
|---|---|
| `{"do":"make_clip","name":"Ball"}` | Writes `library/Ball.clip.json` from the selected shapes and puts an instance where they were. |
| `{"do":"add_clip","src":"library/Ball.clip.json","x":..,"y":..}` | Places an instance at the clip's own size with its middle there. Without x and y: the middle of the scene. In front, on the current layer or in the open holder. |
| `{"do":"swap","src":"library/Star.clip.json"}` | The selected instances show another clip. Name, middle, turn, colours and `play` stay. The size becomes the new clip's size times the stretch the old one had. `set` keeps only what the new clip has with the same type. In every key of the layer with that id. |
| `{"do":"break_apart"}` | Replaces each selected instance, in this key, by a group with the shapes it shows on this frame. |
| `{"do":"instance","play":"hold","first":3,"once":false}` | Sets these on the selected instances; what is left out stays. In every key with that id. |
| `{"do":"set_labels","labels":[{"at":1,"name":"up"}]}` | Replaces the open file's labels. |

**File names.** `pub fn clip_path(project, name) -> Result<String, String>`: keeps the name as typed ("Play button"), drops characters that file systems refuse (`/ \ : * ? " < > |` and those below space), trims, at most 80 characters. `slug` would make it lower case, so do not use it. If the file is there: "There is already a clip called Ball. Choose another name." Compare without regard to capitals, for Mac and Windows.

**make_clip.** The clip's `size` is the bounds of the selected shapes, plus half the widest outline on each side. `fps` is the scene's, `length` 1, one layer "Layer 1", no `background`. The shapes move so the bounds start at 0, 0, and keep their ids. The instance gets a new id and, as `name`, the clip's name with a small first letter and no spaces ("playButton").

Other keys of the layer that hold all the same ids are looked at too, or the tween would break. When the shapes there are the same drawing apart from one common move and stretch (every number within 0.5 % after scaling their bounds to the clip's size), they become an instance with that box. When not, that key stays as it is, and the state gets a one-time `note`: "Frames 12 and 17 show another drawing, so they were left as they are." A squashed ball of one ellipse becomes one clip that is squashed, which is what people want.

The clip file is written at once, before the scene changes. Undo takes the instance back but leaves the file in the library, unused. Say so in the command's comment; deleting is up to the person.

**break_apart.** The group has the instance's id, name, box, turn, colours and opacity, and `"view": clip.size`. Its shapes are what `play::inside` and the settings give for this frame: visible layers back to front, with ties filled in and taken away, pinned shapes at their place, all with new ids. Instances inside stay instances, with `first` set so they show what they showed. `ungroup` finishes the job.

**No loops.** `fn holds(project, src, wanted) -> bool` goes through a clip's file and everything in it, settings' files too. `add_clip`, `swap`, `paste` (075) and `set` (120) ask it when the open file is a clip: "Ball cannot be put inside itself." or, through another, "Ball is already inside Dog, so Dog cannot go inside Ball."

## Several files open

`Scenes` keeps an `Editor` for each. Editing the clip while a scene that shows it is open:

- `Scenes::open(path)` already calls `back()`, which reads changed files again by their stamps. Clips are part of that since 050. Before it, save the file that is being left (when it has no conflict), so the scene shows the newest clip at once.
- With two pages side by side, only one is current, and the other's picture may be old until it is in front. Accept that here.

## The state

`shape` gets, for an instance: `src, clip: { name, length, labels, frame }, play, first, once`. The state gets `clipFile: true` when the open file is a clip, `labels`, `note`, `canBreakApart`, `canMakeClip`.

Native: nothing new but `Studio.addClipFile(name)`, which makes an empty clip of 200 by 200 with 24 frames a second and answers with its path, beside `addScene`; `make()` in `src/studio.ts` gets the kind "clip" for it.

## Tests (`tests/clips.rs`)

- Two shapes → clip → the picture's shapes are in the same place (compare corners through the instance). The file parses, `strobe check` is quiet.
- The ball of `examples/first-bounce` (one ellipse, squashed in 7 keys): all keys become instances, and the tween at frame 6 has the same box as before.
- A key with another drawing is left, with the note.
- `break_apart` then `ungroup` gives the shapes back within 0.05, for an instance that is turned, stretched and flipped.
- `swap` keeps the middle and the stretch. `set` keeps what fits.
- Loops: directly, through a second clip, and through a setting's value. Nothing changes on disk or in the scene.
- The same name in other capitals is refused.
- Two editors: change the clip, open the scene again, and its library has the new clip.
- Undo after each command.

## Left out

The Library tab (100), double click to open (110), settings (120), renaming and deleting clips (100).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
