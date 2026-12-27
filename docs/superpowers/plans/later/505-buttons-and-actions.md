# Buttons, presses, and actions without code
<!-- dangle: depends=500 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `.agents/skills/scene-format/SKILL.md`.

## Goal

The running game reacts to a pointer, the Tab key and a gamepad's cross: buttons show `up`, `over`, `down` and `off` by themselves. Frames and buttons can do simple things without code: stop, play a label, go to a scene, play a sound, open a link, or call a method by name.

Files: `crates/strobe-player/src/format.rs`, `tween.rs`; `crates/strobe-game/src/world.rs`, new `src/input.rs`, `src/buttons.rs`, `src/actions.rs`, new `tests/buttons.rs`; `crates/strobe-core/src/check.rs`; the project template's `scenes` skill.

## The format

In a scene or clip file, next to `labels`:

```json
"menu": true,
"calls": [{"at":13,"call":"land"},{"at":24,"stop":true},{"at":30,"play":"idle"},{"at":48,"goto":"level-2"}],
```

On an instance (`kind: "clip"`):

```json
{"id":"shape-9","kind":"clip","src":"library/Button.clip.json","name":"playButton","x":540,"y":600,"w":260,"h":60,
 "press":{"goto":"level-1"},"says":"Start the game","off":true}
```

```rust
/// Something that happens without code. One field each.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action { Call(String), Goto(String), Play(String), Stop(bool), Sound(String), Link(String) }
/// An action on a frame. Several may be on one frame; they run in the order of the list.
pub struct FrameCall { pub at: u32, #[serde(flatten)] pub action: Action }
```

`flatten` and `deny_unknown_fields` do not go together in serde: write `Deserialize` for `FrameCall` by hand (read a map, take `at`, and exactly one action). Errors: "a call needs one of call, goto, play, stop, sound or link", "a call has two of them".

- `Scene`: `calls: Vec<FrameCall>` sorted by frame (keeping the order within one), `menu: bool`. `Shape`: `press: Option<Action>`, `says: Option<String>`, `off: bool`; errors on other kinds than `clip`. All left out when not used. `VERSION` stays 1. `to_text` writes `calls` one to a line. In a tween they come from the first key.
- `call` holds a name (letters, digits, `_`), never code: ""land()" is not a name. Write only land."
- `goto`: a scene's name without folder and ending, or a label of the same timeline; `link` begins with `https://`, `http://` or `mailto:`.
- `sound`: a file's name without folder and ending, looked for in `audio/`, then `music/`.

## What an action does

Run by `actions.rs` on a node, the **holder**: for a frame call the clip or scene whose timeline it is; for `press` the one that holds the button.

| Action | Does |
|---|---|
| `stop` | the holder's timeline stops |
| `play` | `play(label)` on the holder |
| `goto` | a label of the holder: go there and stand; else a scene: `News::Scene`, and `World` opens it at the end of the step |
| `sound` | `News::Sound { name, volume: 1.0 }` |
| `link` | `News::Link(address)`: the player asks the system or the browser to open it |
| `call` | `News::Call { id: holder, name, by }` (`by`: the button, if one). Without code nobody listens; 515 does. |

`play` or `goto` on a frame call: go on from there in the same step, but at most 100 jumps, then `News::Trouble("library/Ball.clip.json: frame 5 and frame 9 send it back and forth without end.")`.

A call on a frame runs when the timeline comes to that frame, also when several frames pass in one step; not when it stands still there; and on frame 1 when the instance appears. Jumping over frames with `play` or `goto` does not run those between, only the one landed on.

New `News`: `Call`, `Scene(String)`, `Sound`, `Link`, `Over(Id)`, `Out(Id)`, `Press(Id)`, `Release(Id)`.

## Input

```rust
/// Everything that came in since the last step.
#[derive(Clone, Debug, Default)]
pub struct Input { pub fingers: Vec<Finger>, pub keys_down: Vec<Key>, pub keys_up: Vec<Key>, pub typed: String, pub pads: Vec<Pad> }
/// The mouse is finger 0. Places are in the scene's coordinates.
pub struct Finger { pub id: u32, pub x: f32, pub y: f32, pub down: bool, pub touch: bool, pub here: bool }
```

`World::step(&mut self, input: &Input)` takes it from now on. `Key` is a small enum with the names of `game-code.md` and `fn parse(&str)`; `Pad` has `buttons: u32` (bits `a b x y l r l2 r2 select start up down left right`) and two sticks. A press and release between two steps must not be lost: `fingers` may hold the same finger several times, in order.

## Buttons

A node is a **button** when its clip has a label `up`. Any other instance reacts too when it has `press` or when code listens (`World::listen(id, bool)`, used by 520), but changes no state by itself.

**Under the pointer:** go through the tree from front to back and take the first **reacting** node whose area has the point. The area: the outlines of what is on the clip's layer called `hit`, on the frame it shows, or on that layer's first drawing if it has none there; without such a layer, the painted shapes as `hits` in the editor finds them (move that function to `strobe-player` if it is in `strobe-core`; it must not be written twice). What does not react lets the pointer through, but a **menu** does not: while a visible node with `menu` is there, only what is in the front-most one reacts. Invisible, `off` or fully see-through nodes do not react. The `hit` layer is not drawn, here and in `Painter::scene`; the editor still shows it while the clip itself is open.

**States:** `off` when switched off; `down` while the finger that pressed it is down and on it; `over` when the mouse is on it or it is chosen by key; else `up`. A changed state calls `play(state)`, if the clip has that label; without `over` or `down` it stays as it is; without `off` it shows `up` at half strength. A touch has no `over`: lifting the finger goes to `up`.

**Press:** down and up of the same finger on the same button. Sliding off while down shows `over`, and letting go there tells `Release` but not `Press`. `Press` runs the instance's `press` action after `News::Press`. A button that goes away while it is down is forgotten.

**Without a mouse:** `chosen: Option<Id>`. Tab and Shift+Tab go through the reacting nodes in the order they are drawn. Enter, Space or `a` presses the chosen one: `down` while held, `Press` when let go. Arrow keys, the cross and the left stick choose the nearest one in that direction only while a menu is open, or when something is chosen already by Tab; in a menu the first is chosen from the start, but shows `over` only once a key or gamepad was used. Moving the mouse ends choosing. `World::uses(&Input) -> bool` tells whether such a key was used up, so that 535 does not hand it to the game as well.

`World::buttons(&self) -> Vec<{ id, says, off, x, y, w, h }>` for screen readers: `says`, else the value of a text setting `label`, else the instance's name, else the clip's name.

## Checks

`strobe check`: a `goto` that is neither label nor scene, or both ("goto "end" in scenes/main.scene.json is a label here and also a scene. The label wins."); a `play` label or sound that does not exist; a clip with `over` or `down` but no `up`.

## Tests

- Round trips, and an error for each wrong form. Old files save byte for byte the same.
- A scene with one button: move onto it, press, slide off, let go; press again and let go on it. States and news in exact order.
- Press and release within one step still presses.
- Two overlapping buttons: the front one. One behind an open menu: nothing.
- A `hit` layer larger than the picture; it is not among the painted vertices.
- Tab, Enter, and the cross in a menu of 2 by 2 buttons.
- Frame calls: passed over by speed, jumped over, on frame 1, in a loop without end.
- `off`: no news, half strength or the `off` label.
- `press: goto` opens the other scene after the step, and its nodes are new.

## The guide for agents

In `scenes`: buttons, `press`, `calls`, `menu`, `says`, with one example of each.

## Left out

Fields for this in the window, showing calls in the timeline (555), code, playing the sounds, dragging.

## When you are done

- Quick check while working: `cargo test -q -p strobe-game -p strobe-player -p strobe-core`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
