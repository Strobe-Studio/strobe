# Brush with pressure, and the eraser
<!-- dangle: depends=165 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Draw filled strokes that grow and shrink with the pen's pressure, and rub parts of shapes away, as in Flash. It carries out "Vector brush with pressure (B)" and "Eraser (E)" of the mockup.

Files: `crates/strobe-core/src/editor.rs`, new `brush.rs`, new `tests/brush.rs`; `ext/strobe-native/src/lib.rs` only if a pointer call names its fields; `src/studio.ts`, `src/stage.tsx`, `src/tools.tsx`, `src/properties.tsx`, `src/commands.ts`, `src/tabs.ts`, `docs/design/window.md`, new `Brush.test.tsx`.

A brush stroke is a closed, filled `path` with handles (140), no outline, in the current fill colour. No new format.

## Pressure from the window

`Command::Pointer` gets `pressure: Option<f32>` (0 to 1; none for a mouse) and `more: Vec<[f32; 3]>`: x, y, pressure of the places the system put together since the last move, oldest first. In `src/stage.tsx` take them from the pointer events: nsh has `pressure` and `coalesced` on touch and pen events, and `eraser` when a pen is turned round. Read `.nsh/types/nsh/types.d.ts` to see which event a pen gives on Linux. A mouse that always reports the same pressure counts as none.

## The brush (`Tool::Brush`)

- **Settings:** `size` 1 to 400 (at first 12), `smooth` 0 to 100 (50), `pressure` yes or no (yes), `join` yes or no (no). `{"do":"brush","size":12}`, each may be left out; the window remembers them as it does `show` (132), not the file. `[` and `]` make it smaller and larger.
- **While drawing** show the stroke as round dabs joined by straight pieces, in one `fill` with the non-zero rule, added to as the pointer moves. Do not combine anything yet. The width at a place is `size * (0.15 + 0.85 * pressure)`; without pressure it is `size`. Even the pressure out over 3 places.
- **On release:**
  1. Drop places nearer than 0.5 view points to the last one. Thin the line with `simplify` (already used by the pencil) at a distance that grows with `smooth`: 0.3 to 3 view points in scene units.
  2. Go along the middle line, put a point on each side at half the width, and round caps at both ends. Where the line turns sharply, or the stroke crosses itself, the sides would cross: so make one piece for each part of the line (two circles and the shape between them), all wound the same way, and join them **in one call** of `combine` (160). One call for each piece is ten times slower.
  3. The result has hundreds of small pieces. Take points along it every half view point, thin them again, and give them even handles; keep a corner where the direction changes by more than 50 degrees. Aim for under 40 points on an ordinary stroke. It must stay within 0.5 view points of the exact outline.
- A click makes a dot: an `ellipse`.
- With `join` on, a stroke that touches a shape of the same colour drawn by the brush or bucket on this layer and key becomes part of it (`add`). Off at first, because joined shapes lose their own tweens.
- The new shape goes on the current layer or in the open holder, so painting inside a shape is clipped by it. It is **not** selected, so the next stroke can begin at once. One stroke is one undo step.
- If `combine` fails, keep the stroke as separate pieces in a group and say nothing.

## The eraser (`Tool::Eraser`)

- The same stroke, with its own `size` (24), subtracted on release from every shape it touches on the current layer or in the open holder. With shapes selected: from those only. A pen turned round erases whatever the tool is.
- While rubbing, show the stroke in the background's colour at 80 %.
- What remains keeps id, colours and inside. A shape with nothing left is removed. A shape in two pieces stays one shape with `rings`; Split into pieces (160) parts it.
- Open lines are cut where the eraser covers them (use the cutting of 165), and keep their outline.
- Rectangles and ellipses become paths. Groups: each shape inside. Pictures, SVG drawings and clips are left alone; when only such things were touched: "The eraser works on shapes. Break the clip apart first."
- Only this key changes. The tween to the next key goes on as a morph.

## The window

Brush (B, icon `brush`) and Eraser (E, icon `eraser`) in the tools. With one of them, Properties shows its settings with nothing selected: Size, Smoothing, Pressure, Join. A stroke is not selected, so Properties does not come forward by itself; the test presses its tab. The pointer on the stage is a thin ring of the real size, drawn by the engine through `hover` (145). Add the keys to `docs/design/window.md`.

## Tests

- A straight stroke of 100 with size 10 and no pressure has the area `1000 + π·25` within 1 %, and fewer than 12 points. With pressure from 0 to 1, the end is wider than the start.
- A figure of eight, a stroke that goes back over itself, and a spiral: no holes where the brush has been (sample points along the middle line), and holes where it has not.
- 300 places of pressure: release takes under 150 ms in a release build. Print the time.
- Eraser: through a square gives two pieces and one id; over a whole shape removes it; across an open line gives two lines; a selected shape protects the others; undo.
- Inside a turned group the stroke is where it was drawn.
- Window: a curved stroke, picture; rub through it, picture. Pressure in window tests only if `.nsh/types/nsh/test.d.ts` can send it; otherwise the engine test covers it. Say in your report whether a real pen was tried.

## Left out

Brush shapes and textures, tilt, painting pixels (later step), the eraser on pictures.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core` and `scripts/hidden.sh nsh test --target linux Brush.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
