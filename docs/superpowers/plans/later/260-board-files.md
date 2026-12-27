# Board files in the engine
<!-- dangle: depends=250 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A board is a scene file with frames on an endless page. This plan does the file, the commands on frames and drawing it; the page in the window is 270. It carries out "Boards" in `docs/design/text-and-boards.md`.

> Boards are YAML in the form of 057, read by `scene_text.rs` (056) and written by it, one frame and one arrow per line. The JSON below shows the content.

Files: `crates/strobe-core/src/scene_text.rs`; `crates/strobe-player/src/format.rs`, new `src/board.rs`; `crates/strobe-core/src/editor.rs`, new `boards.rs`, new `tests/boards.rs`, `project.rs`, `check.rs`; `crates/strobe-cli/src/render.rs`; the template's `AGENTS.md`.

## The format

`boards/story.board.yaml`, read by the same `Scene::parse`:

```json
{
"strobe": 1, "name": "Story", "size": [1280, 720], "fps": 24, "length": 1,
"board": {
"frames": [
  {"id":"shot-1","kind":"shot","name":"The ball hangs","x":0,"y":0,"w":1280,"h":720,"seconds":2,"note":"It hangs in the air."},
  {"id":"shot-2","kind":"shot","guess":true,"name":"It hits the ground","x":1400,"y":0,"w":1280,"h":720,"seconds":0.3,"sounds":[{"src":"audio/bounce.wav","at":0.1}]},
  {"id":"title","kind":"screen","name":"Title","x":0,"y":1000,"w":1280,"h":720,"fill":"#fde7c3"}],
"arrows": [
  {"id":"arrow-1","from":"title","at":"playButton","to":"shot-1","text":"Press Play"}]},
"layers": [
{"id": "layer-1", "name": "Layer 1", "keys": [{"at": 1, "shapes": []}]}
]}
```

```rust
pub struct Board { pub frames: Vec<Frame>, pub arrows: Vec<Arrow> }
pub struct Frame { pub id: String, pub kind: FrameKind, pub guess: bool, pub name: String, pub x: f32, pub y: f32, pub w: f32, pub h: f32,
                   pub fill: Option<String>, pub seconds: Option<f32>, pub note: String, pub sounds: Vec<Cue> }
pub struct Cue { pub src: String, pub at: f32 /* seconds into the shot */ }
pub enum FrameKind { Shot, Screen, Character, Sketch }
pub struct Arrow { pub id: String, pub from: String, pub at: String /* a shape's name in it */, pub to: String, pub text: String }
```

- `Scene` gets `pub board: Option<Board>`, left out of files without one. The end `.board.yaml` and the part `board` belong together; one without the other is an error.
- A board has `length` 1, and each layer has one key at 1. More is an error: "A board has no timeline. Put moving things in a clip."
- `size` is the game's screen and the size of a new frame. `fps` is used when the shots play.
- `seconds` and `sounds` only for shots; over 0, at most 600. Left out: 2.
- Frames: at least 1 by 1, ids unique among frames, shapes and arrows, since `boards/story.board.yaml#shot-2` is how other files point at one. `to_text` and `scene_text` write one frame and one arrow per line.
- Frames may overlap or be turned over by others: a later one is in front.
- `at` and ends of arrows that lead nowhere are kept, and `strobe check` reports them. Deleting a frame in the editor takes its arrows along.
- `VERSION` stays 1.

## board.rs

```rust
/// The frame a point is on: the last in the list that has it.
pub fn frame_at(b: &Board, p: [f32; 2]) -> Option<&Frame>
/// The shapes in each frame, by the middle of their bounds, back to front. None: on the open page.
pub fn contents<'a>(scene: &'a Scene) -> Vec<(Option<&'a str>, Vec<&'a Shape>)>
/// One frame as a scene of its own: its size, its fill, its shapes moved to its corner.
pub fn cut(scene: &Scene, frame: &str) -> Option<Scene>
/// Everything there is, for fitting the view.
pub fn extent(scene: &Scene) -> [f32; 4]
```

`cut` keeps ids, layers and names, and sets `length` to the shot's `seconds` in frames (at least 1). It is what playing the shots (290), pictures for agents and "Make scenes" (700s) use.

## Commands (boards.rs)

| Command | Does |
|---|---|
| `{"do":"add_frame","x":..,"y":..,"w":..,"h":..,"kind":"shot"}` | Everything may be left out: the game's size, right of the last frame with 120 between, or at the start of a new row when the row has 4. |
| `{"do":"set_frame_box","id":"shot-2","x":..,"y":..,"w":..,"h":..}` | Moving takes along what is in it; sizing does not. |
| `{"do":"set_board_frame","id":"shot-2","name":..,"note":..,"seconds":..,"fill":..,"kind":..}` | `kind` also removes `guess`. |
| `{"do":"copy_frame","id":"shot-2"}` | With its contents, right of it; what lay to the right in that row moves over. |
| `{"do":"order_frame","id":"shot-2","to":0}` | The place in the list, which is the order the shots play in. |
| `{"do":"add_arrow",…}`, `{"do":"set_arrow",…}` | |
| `{"do":"delete"}` | Also for selected frames. With a frame goes its contents; with `"keep":true` only the frame goes. |

(`set_frame` is the timeline's command already, so the names here differ.) Each is one undo step and gets its line in `EXAMPLES` of `editor.rs` (067; a test there asks for it), so `strobe change` works on boards. All ordinary commands work on boards. `selected` may hold ids of frames and arrows. Timeline commands answer "A board has no timeline."

**A new frame's id** is its kind with a number that was never used in this file: `shot-3`. The id stays when the kind changes. **Its kind** is guessed, with `"guess": true`, in this order: the size of the game's screen, and the frames nearest to it are screens or an arrow leads there: `screen`; the game's size otherwise: `shot`; upright (higher than 1.2 times its width): `character`; else `sketch`. An agent guesses better later, by looking.

**Pointer:** `editor.rs` gets `Tool::Frame` (drag: a frame; click: one of the game's size). With Move: pressing a shape picks the shape. Pressing a frame's title or its edge picks the frame. Pressing empty room inside a frame starts the box selection, it does **not** pick or open the frame. Drawing tools never look at frames. This is the rule people asked for: draw anywhere at once.

## Drawing

`Painter::scene` draws the shapes only, so a board shown by something that knows nothing of frames is still right. `Editor::paint` draws first the frames (their `fill`, or white, with a thin edge), then the shapes, then the arrows. No dark surround, and 130's rule that the page cannot leave the view does not hold here: instead at least one frame or shape stays partly visible. "Fit" fits `extent`. The page's ground is `#1d1e22`.

## Elsewhere

- `kind()` gives `"board"` for `.board.yaml`. `misplaced`: "boards belong in boards/". Everything that walks over scenes and clips (checks, uses, reading files, renames of styles) also walks over boards.
- `Studio.add_board(name)` makes one with three shots in a row, empty, and four layers, front to back: Notes, Characters, Things, Background (`docs/design/script-to-boards.md`). The chosen one is Things. In the file they stand back to front, as in a scene.
- `strobe render boards/story.board.yaml#shot-2 --out shot.png` makes a picture of one frame; without `#…`, of the whole board, at most 4,096 wide.
- `strobe check`: ends of arrows, sounds that are not there, two shots with one name.

## Tests

- Round trip. Each rule above with its message. Old scenes are the same byte for byte.
- `contents`: a shape over an edge belongs by its middle; two frames on top of each other; the open page.
- Move a frame with a group and a text in it: they move, one undo brings all back. Sizing leaves them.
- `copy_frame` gives new ids and keeps `name`s. Ids are not used again after a delete in the same session.
- `cut`: the shape is at the same place in the picture.
- Pressing in the empty part of a frame and dragging with the Pencil draws. With Move it draws the selection's box.
- Render the board above with a few shapes and one frame alone, and look at both.

## The guide for agents

In the template's `AGENTS.md`: `boards/` holds `.board.yaml` files, one paragraph and the example's frames. The full skill comes in 280.

## Left out

The window (270), arrows on the page (280), playing (290), comments, "Make scenes".

## When you are done

- Quick check while working: `cargo test -q`.
- Every new test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
