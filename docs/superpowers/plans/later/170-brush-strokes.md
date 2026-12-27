# Brush strokes that stay lines
<!-- dangle: depends=167 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

Draw with a brush that feels the pen's pressure. The stroke stays a line: its path, width, style and pressure can be changed later. A switch paints filled shapes as Flash did, and any line can become a shape later. It carries out "A line stays a line" in `docs/design/lines.md` and "Vector brush with pressure (B)" of the mockup.

Files: `crates/strobe-core/src/editor.rs`, new `brush.rs`, new `tests/brush.rs`; `ext/strobe-native/src/lib.rs` only if a pointer call names its fields; `src/studio.ts`, `src/stage.tsx`, `src/tools.tsx`, `src/properties.tsx`, `src/commands.ts`, `docs/design/window.md`, new `Brush.test.tsx`.

A stroke is an open `path` with handles (140), `stroke`, `width` and `line.widths` from the pressure (156). No new format.

## Pressure from the window

`Command::Pointer` gets `pressure: Option<f32>` (0 to 1; none for a mouse) and `more: Vec<[f32; 3]>`: x, y, pressure of the places the system put together since the last move, oldest first. In `src/stage.tsx` take them from the pointer events: nsh has `pressure` and `coalesced` on touch and pen events, and `eraser` when a pen is turned round (172 uses it; carry it now). Read `.nsh/types/nsh/types.d.ts` to see which event a pen gives on Linux. A mouse that always reports the same pressure counts as none.

## The brush (`Tool::Brush`, B, icon `brush`)

- **Settings:** `size` 1 to 400 (at first 12), `smooth` 0 to 100 (50), `pressure` yes or no (yes), `filled` yes or no (no), `join` yes or no (no, only with `filled`). `{"do":"brush","size":12}`, each may be left out; the window remembers them as it does `show` (132), not the file. `[` and `]` make it smaller and larger. The style is the one of the section Line (157), so ink, pencil and marker work.
- **Color:** a stroke is a line, so it has the **outline** color. With `filled` it has the **fill** color. The section shows the swatch that counts first.
- **While drawing** show the stroke as it will look, through 156's `strip`, made longer as the pointer moves; the wobble may settle when the pen lifts. Width at a place: `size * (0.15 + 0.85 * pressure)`; without pressure `size`. Even the pressure out over 3 places.
- The new shape goes on the current layer or in the open holder, so painting inside a shape is clipped by it. It is **not** selected, so the next stroke can begin at once. One stroke is one undo step.
- A click makes a dot: a path with one place twice, which 156 draws as a dot. With `filled` an `ellipse`.

## On release: few points

1. Drop places nearer than 0.5 view points to the last. Even x and y out over 3 places on each side, but not across a turn of more than 30 degrees: in a trial evening out over a tight scribble pulled its turns in by 3 units.
2. **The path:** `kurbo::simplify::simplify_bezpath` (0.13, in `strobe-core` since 160) with a distance that grows with `smooth`, 0.3 to 3 view points in scene units. Corners over 50 degrees stay corners. Write its cubics as points with `handles`.
3. **The graph:** width over length, in percent of the largest width, which becomes the shape's `width`. Begin with the first and last place; add the place where 156's curve is furthest off until all are within 4 %; at most 40 points. Without pressure there is no list.

Measured with 300 places and a little noise (release):

| Stroke | kurbo at 1 unit | thinned at 1 unit, no handles | Points of the graph, within 4 % |
|---|---|---|---|
| arc | 3 points, 0.8 off | 17 points, 0.3 off | 5 |
| S | 5, 0.6 | 22, 0.45 | 8 |
| figure of eight | 9, 0.7 | 43, 0.75 | 8 |
| scribble | 23, 3.6 | 65, 3.0 | 13 |

kurbo took 0.05 to 1.3 ms. So a stroke has under 10 points where one thinned as the pencil does it has 20 to 40, and it is easy to bend afterwards. The Pencil may use the same function; change it only if its tests stay as they are.

## Filled strokes, and turning a line into a shape

`{"do":"line_to_shape"}`, in the Edit menu **Turn line into shape**, for selected lines and outlines; the switch **Paint as shape** runs the same function on release.

1. Take 156's places with their half widths, after style, dashes and wobble. Make one closed piece for each part (two circles and the shape between them; the point of a sharp corner; an arrowhead), all wound the same way, and join them **in one call** of `combine` (160). One call for each piece is ten times slower (65 ms against 580 for 200 dabs).
2. The result has hundreds of small pieces. Take points along it every half view point and run step 2 from above at 0.3 view points, corners over 50 degrees kept. Aim for under 40 points on an ordinary stroke; it must stay within 0.5 view points. This is `pub fn neat(area, unit) -> Shape`; the bucket (175) and the eraser (172) use it too.
3. The shape has the line's color as fill, no outline, id and name of the line. A line that was an outline first is separated (166). In every key with that id; when a key cannot be done, none is, and the note says why.
- A rough pencil line of two passes becomes one shape; that it looks a little different is fine.
- If `combine` fails, keep the pieces in a group and say nothing.
- **Join** (only with `filled`): a stroke that touches a shape of the same color drawn this way on this layer and key becomes part of it (`add`). Off at first, because joined shapes lose their own tweens.

## The window

With the brush, Properties shows its settings with nothing selected: Size, Smoothing, Pressure, **Paint as shape**, and with that Join. Below it the section Line. A stroke is not selected, so Properties does not come forward by itself; the test presses its tab. The pointer on the stage is a thin ring of the real size, drawn by the engine through `hover` (145). Add B, `[` and `]` to `docs/design/window.md`.

## Tests

- A straight stroke of 100 with size 10 and no pressure: 2 points, no `widths`. With pressure from 0 to 1 the end is wider than the start and `widths` has under 6 points.
- The four strokes of the table with a fixed seed: number of points and distance no worse than twice the table.
- Change the width, the style and a point of a stroke afterwards; the graph stays.
- Filled: the same straight stroke has the area `1000 + π·25` within 1 % and fewer than 12 points. A figure of eight, a stroke that goes back over itself, a spiral: no holes where the brush has been, and holes where it has not.
- Line into shape: pictures before and after differ by less than 1 % of the pixels, for a dashed curve, an ink stroke with an arrowhead, and an ellipse's outline over 3 keys.
- 300 places of pressure: release takes under 20 ms, filled under 150 ms, in a release build. Print both.
- Inside a turned group the stroke is where it was drawn.
- Window: a curved stroke, then another width and Pencil as style, pictures; the switch on, a second stroke, picture. Pressure in window tests only if `.nsh/types/nsh/test.d.ts` can send it; otherwise the engine test covers it. Say in your report whether a real pen was tried.

## Left out

The eraser (172), own brushes (174), tilt, painting pixels, brushes made from pictures.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core brush` and `scripts/hidden.sh nsh test --target linux Brush.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
