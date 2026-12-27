# Zoom and pan the stage
<!-- dangle: depends=120 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

The stage always shows the whole scene. This plan lets people zoom in and move about. Grids, snapping and the drawing tools after it need this.

Files: `crates/strobe-core/src/editor.rs`; `ext/strobe-native/src/stage.rs`; `src/studio.ts`, `src/stage.tsx`, `src/tools.tsx`, `src/commands.ts`, `App.tsx` (Alt), `docs/design/window.md`, new `Zoom.test.tsx`.

## The engine

Today `fit(size, w, h, margin)` in `editor.rs` works out the corner and scale each time, for `Pointer` and for `paint`. Replace both uses by one:

```rust
/// How the stage is looked at. Not saved in the scene.
#[derive(Clone, Copy, PartialEq)]
pub enum Look { Fit, At { scale: f32, middle: P } }
/// Where the scene's corner lands in a view of this size, in view points, and how large a scene unit is.
pub fn view(&self, w: f32, h: f32) -> (P, f32)
```

`scale` is view points for each scene unit and `middle` the scene point in the middle of the view, so a larger window shows more around the same place. `Fit` uses `fit` with `MARGIN`. `paint` gets pixels (`w * ratio`): work the view out in points and multiply by `ratio`, so pointer and picture always agree.

| Command | Does |
|---|---|
| `{"do":"look","fit":true}` | The whole scene |
| `{"do":"look","scale":1,"w":..,"h":..}` | This scale, around the middle of the view |
| `{"do":"look","by":1.25,"x":..,"y":..,"w":..,"h":..}` | Zooms by this much; the scene point under x, y stays there |
| `{"do":"look","move":[dx,dy],"w":..,"h":..}` | Moves the picture by view points |
| `{"do":"look","selection":true,"w":..,"h":..}` | Fits what is selected, or everything |

Scale runs from 0.05 to 64. The scene cannot leave the view: at least 40 view points of it stay visible. These are not undo steps and do not make the scene dirty. Each open scene keeps its own look. The state gets `zoom` (1 is 100 %) and `fitted`. What `paint` draws around the scene (the four dark rectangles) must cover the whole view at every zoom. While playing the look stays.

In the state's hot path nothing else changes, so a wheel turn stays cheap: do not clone the scene for `look` (`run` clones it at the start of each command; answer `look` before that).

## The window

- **Ctrl + wheel** zooms around the pointer, a notch by 1.2, a touchpad smoothly (`deltaMode` tells which; `onWheel` in `.nsh/types/nsh/types.d.ts`). **Pinch** (`onPinch`) too. **Wheel** alone moves up and down, with Shift sideways, a touchpad in both directions. **Dragging with the middle button** moves.
- Tools: Pan (H), drag to move; Zoom (Z), click for closer, Alt+click for further, drag a box to fill the view with it. Space stays Play and stop. Alt on its own opens the menu (`alone` in `App.tsx`): a press of the mouse while Alt is down must set `alone` to false, or letting go after Alt+click opens the menu.
- Ctrl+= and Ctrl+-: closer and further. Ctrl+0: fit. Ctrl+1: 100 %. Ctrl+2: the selection. In the View menu too, and in `docs/design/window.md`.
- The mockup's label at the bottom right of the stage ("100%") is a button in `src/stage.tsx`, in a row that 134 adds to; captions stand at the bottom in the middle and must not be covered on a narrow side: a menu with Fit, 50, 100, 200, 400 % and Selection.
- The pointer's shape follows the tool: `grab`, `grabbing`, `zoom-in` (check the names in `cursor`).

`src/stage.tsx` sends a pointer move only while dragging today. Keep it so; tools that need it while hovering ask for it later.

## Tests

- Engine: after a zoom around a point, a pointer at the same view point hits the same shape; the same after the window's size changed; the limits; two scenes keep their own look; `undo` does not touch it; `dirty` stays false.
- In a view of 2 pixels per point the picture and the pointer agree (compare `view` times 2 with what `paint` uses).
- Window: in a scene of its own draw a shape, wheel with Ctrl over the stage, see the label change, drag the shape, Ctrl+0. Pictures at 400 % and at 25 %. Test with real wheel events (`app.wheel`, see `.nsh/types/nsh/test.d.ts`).

## Left out

Turning the view, rulers and grids (132), a second window on the same scene.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core` and `scripts/hidden.sh nsh test --target linux Zoom.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
