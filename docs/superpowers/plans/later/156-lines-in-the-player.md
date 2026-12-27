# Line styles and changing width in the player
<!-- dangle: depends=155 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A line can be dashed, dotted, a rough pencil, ink or a marker, can have arrowheads, and can be thick in one place and thin in another. This plan does the format, the triangles and the tweens. It carries out "A line stays a line", "Changing width", "The same everywhere" and "Tweens" in `docs/design/lines.md`.

Files: `crates/strobe-player/src/format.rs`, `paint.rs`, `tween.rs`, new `src/line.rs`, new `src/noise.rs`, `tests/` (new `lines.rs`); `crates/strobe-core/src/editor.rs` (`hits`, and the `line` command); the template's `drawing` skill.

## The format

`Shape` gets `line: Option<Box<Line>>`, left out when there is none. The fields are in the table of `docs/design/lines.md`; `edge`, `from` and `sides` come in 166 and own brushes in 174. Unknown fields are an error.

```json
{"id":"arrow","kind":"line","x":10,"y":10,"w":200,"h":0,"stroke":"#22252b","width":8,"line":{"style":"dashed","dash":[3,2],"end":"arrow"}}
{"id":"tail","kind":"path","x":0,"y":0,"w":300,"h":80,"points":[[0,0],[50,100],[100,20]],"smooth":true,"stroke":"#22252b","width":20,"line":{"widths":[[0,10],[40,100,"sharp"],[100,0]]}}
```

(Use whatever kind the Line tool writes today; if that is an open `path`, the first example is one.)

Rules, each with a message that names the shape: places go up from 0 to 100, at most two at the same place, at most 200 points; widths 0 to 400; `dash` has 1 to 8 numbers from 0 to 100 and their sum is over 0.1; `shown` goes up; `redraw` 1 to 60. `line` on a picture, an instance or a group is an error. On a text it works, and each outline of a letter counts as a line of its own.

**A shape without `line` keeps today's code path, byte for byte the same mesh.** Do not route it through the new code.

## A style is a set of numbers

```rust
pub struct Look { pub rough: f32, pub wave: f32, pub uneven: f32, pub passes: u8, pub see: f32, pub nib: [f32; 2],
                  pub cap: Cap, pub join: Join, pub dash: Vec<f32>, pub widths: Vec<At> }
```

| Style | rough | wave | uneven | passes | see | nib (flat, angle) | Other |
|---|---|---|---|---|---|---|---|
| solid | 0 | | 0 | 1 | 1 | 0, 0 | round, round |
| dashed | | | | | | | `dash` [3, 2], flat ends |
| dotted | | | | | | | `dash` [0, 2], round ends |
| pencil | 0.18 | 1.4 | 0.27 | 2 | 0.85 | | |
| ink | 0 | 6 | 0.10 | 1 | 1 | 0.25, 45 | `widths` [0,10] [12,100] [85,100] [100,5] when the shape has none |
| marker | 0.02 | 5 | 0.04 | 1 | 0.65 | 0.5, 45 | flat ends |

`rough` moves the line sideways, `uneven` changes its width, both as a part of the width; `wave` is the length of one wobble in widths. `passes` 2 draws a second, thinner line (0.6) with its own wobble. `nib`: the width across is multiplied by `flat + (1 - flat) * |sin(direction - angle)|` with `flat` being 1 minus the number in the table. These are starting values: render all six, look, and change them until they look like their names. Write the final table into `docs/design/lines.md`.

## From line to triangles: line.rs

```rust
pub struct Dab { pub at: Point, pub r: f32, pub corner: bool }
/// Triangles for a line of places, each with half its width. They may lie over each other.
pub fn strip(dabs: &[Dab], closed: bool, join: Join, cap: Cap, tolerance: f32, out: &mut Mesh)
```

1. Flatten `path()` with the tolerance of today's strokes. Mark a place as `corner` when the direction turns there by more than 20 degrees **and** it is an end of a segment of the path, not of a piece of a curve.
2. Add places: at each width point; when the width changes, one for each half width of length (16 to 200); when rough, 3 for each wobble. Sort by length, drop those nearer than 0.001.
3. **Width at a place:** a cubic between the points whose slope at a point is the weighted harmonic mean of the slopes beside it, and 0 at a high or low point and at both ends (Fritsch and Carlson's rule). It never goes beyond the points. A `sharp` point uses the straight slope on both sides. Two points at one place give two dabs at one place.
4. Cut to `shown`, then into dashes. Widths and wobbles keep counting on the **whole** line, so nothing slides while it draws itself on. On a closed line the pattern is stretched a little so a whole number fits. A dash is a line of its own with ends; it follows bends and changes width inside. Dash lengths use `width`, not the width at that place. At most 10,000 dashes a line: beyond that draw it solid, and `strobe check` says so.
5. `strip`: for each piece two triangles between its two cross lines.
   - **Small bend** (cosine over 0.985): both pieces share the cross line in the middle, no fan.
   - **Larger bend:** each piece has its own cross line, and the outer side is filled from the middle: a fan (round), one triangle (flat), or that triangle and a point (sharp). The point is at most 4 half widths from the middle, else flat. Bends that are not corners of the drawing always get the fan.
   - **Inner side:** the pieces lie over each other. Nothing to do.
   - **The width changes faster than the line goes on** (difference of the half widths over 0.7 of the distance): with round ends put a whole dot at both places. Without this a short, thick stroke loses its rounding.
   - **No length at all** (under 0.0001): one dot of the largest width, a square for `square`, nothing for `flat`. This is also what makes the dots of `dotted`.
   - Places on top of each other: skip those with equal width; a piece without length takes its neighbour's direction. No division by zero, no NaN: test it.
6. Arrowheads are 3 widths long and 3 wide (`open`: two lines; `dot`: 2 widths; `bar`: 3 wide, 0.5 long), triangles in the same mesh. They use `width`, not the graph, so a line with thin ends still has a head. The line ends inside the head. With `shown` the head sits where the line ends now.

**Measured in a trial** (release, one line of 90 to 320 places, against lyon 1 with `with_variable_line_width`; "missing" is the part of the true area that no triangle covers, tried at 160,000 places):

| Line | own: missing | lyon: missing |
|---|---|---|
| S curve, loop, hairpin, zigzag | under 1 % | under 0.3 % |
| 10 long, 40 thick, thin at both ends | 0.8 % | 75 % |
| step from 30 % to 100 % | 1.4 % | 7.7 % |
| time for the triangles of a loop | 5 µs, 172 triangles | 21 to 27 µs, 249 triangles |

With flattening and widths the loop took 10 µs, as pencil 35 µs and 640 triangles. The code without dashes and arrowheads was 14 KB packed as a whole wasm module, with memory handling. **Limit: the player probe may grow by 25 KB packed.** Do not use lyon for these lines, and add no crate.

## See-through lines, and crossings

A solid color hides triangles that lie over each other. When the color, the opacity or `see` makes the line see-through: `clip` with the line's mesh, then one rectangle over its bounds in the line's color, then `unclip`. So a crossing is not darker. `passes` are clips one after the other: there the darker crossing is wanted. The GPU needs nothing new. Inside a mask (180) only the triangles count.

## Roughness

`noise.rs`: `hash(seed: u32, n: i32) -> f32` with whole numbers only (wrapping multiply and shift), and `noise(seed, x)` smooth between them, -1 to 1. The seed is a hash (FNV-1a) of the shape's id, plus the pass, plus with `redraw` the frame divided by it. No clock and no random numbers.

The wobble is a function of the **part** of the line's length, with `round(length / (wave * width))` wobbles, so a line that grows does not crawl.

## Tweens

`between(a, b, t)` puts into the shape a value that is not in the file: `#[serde(skip)] way: Option<Box<Way>>` with both lines and `t`. The drawing reads it.

- **Same number of width points:** place and width of each point are mixed. A bulge travels.
- **Different numbers,** or only one has any: read both graphs at the place and mix the two widths. Exact at both keys. Mixing `ink`'s own ends works the same way.
- **Roughness:** both wobbles are worked out, each with its own number of waves, and mixed. No flicker, and no jump at the keys. The other numbers of `Look` are mixed.
- **Dashes:** mixed one by one when the lists are as long as each other; from solid to dashed the gaps grow from 0. Else the list changes at the second key. `dash_at` and `shown` are mixed. Ends, corners and heads change at the second key.
- **`morph`** turns and rotates the second outline to fit. The same turn and shift must be applied to b's widths, wobble and dashes.
- A line on one side only: the other is a plain line of its width.
- **When the editor makes a key in a tween** the way has to become numbers: take 13 even places and all points of both lists, drop those that change the graph by less than 0.5. In the trial 15 points were at most 1.4 % off and 27 points 0.2 %.

## The editor

- `{"do":"line","style":"ink","widths":[[0,0],[50,100],[100,0]],"end":"arrow"}` sets what is given on all selected lines, `null` removes a field; an empty `line` disappears from the file. `"part": true` as in 155. One line in `EXAMPLES` when that exists (700).
- `hits` uses the largest half width of the two nearest width points, and at least what it uses today.
- Bounds for selecting and fitting count the largest width.

## Tests

- Both examples in `examples/` save the same, and a scene without `line` gives the same mesh as before (compare numbers).
- Each rule's message. Round trip of every field.
- `strip`: a grid of points against the true area for a curve, a loop, a sharp corner with each join, a hairpin, a step, a line 10 long and 40 thick, one of no length with each end. Under 2 % missing, nothing outside except sharp points. No NaN for 2,000 random lines (fixed seed).
- Dashes: `[3,2]` on a line of 100 with width 4 has 5 dashes; a closed square has whole ones; 50 % shown shows the same dashes as the whole line has there.
- A loop at half opacity: the pixel on the crossing is the same as beside it.
- Rough: two runs and two `Painter`s give equal numbers; in a tween no point moves more than 1.5 widths of a wobble between neighbouring frames; with `redraw: 2` frames 1 and 2 are equal, 3 is not.
- Tween with 3 to 3 points: the middle's place is halfway. 3 to 5 points: exact at both ends. A morph of a triangle to a square with widths: at t near 0 it is a's picture.
- Time: 1,000 pencil lines, release. Print it. Over 12 ms: keep meshes of lines that did not change from frame to frame (the painter's cache of 200), and below 1.5 pixels of width leave the wobble out.
- Render all six styles, each with even and thin ends, as one picture and look at it.

## The guide for agents

In `drawing`: the example above, the six styles in one line each, and "Change `line`, never draw the line as a filled shape."

## Left out

Properties (157), inside and outside edges and single sides (166), the graph (167), pressure (170), own brushes (174), pictures as brushes.

## When you are done

- Quick check while working: `cargo test -q -p strobe-player`.
- Every new test above exists and passes, and you have looked at the pictures made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
