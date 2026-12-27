# Groups, and shapes inside a shape
<!-- dangle: depends=020 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A shape can hold other shapes. A `group` only holds them; any shape with an outline also clips them. What is inside moves, turns, stretches and tweens with its holder. This plan does the file format, the tweens and the drawing. Editing comes in 070. It carries out "Layers, groups and masks" in `docs/design/library.md`.

Files: `crates/strobe-player/src/format.rs`, `tween.rs`, `paint.rs`; `crates/strobe-core/src/check.rs` if it reads shapes itself; the template's `scenes` skill. `crates/strobe-cli/src/flash.rs` only where the compiler asks.

## The format

```json
{"id":"arm","kind":"group","name":"left arm","x":400,"y":200,"w":120,"h":60,"rot":-30,"pivot":[0,0.5],"opacity":0.5,"inside":[
  {"id":"sleeve","kind":"rect","x":0,"y":10,"w":80,"h":40,"fill":"#3b82f6"},
  {"id":"hand","kind":"ellipse","x":70,"y":5,"w":50,"h":50,"fill":"#fca5a5"}]}

{"id":"ball","kind":"ellipse","x":500,"y":140,"w":120,"h":84,"view":[120,120],"fill":"#ef4444","stroke":"#1f2430","inside":[
  {"id":"shade","kind":"ellipse","x":20,"y":50,"w":120,"h":100,"fill":"#7f1d1d","blend":"multiply"}]}
```

New on `Shape`, all left out of the file when not used:

| Field | Meaning |
|---|---|
| `kind: "group"` | Has no outline and no colours of its own: `fill`, `stroke` or `points` on it are an error. It never clips. |
| `inside` | Shapes, back to front. They are drawn over the holder's fill and under its outline, and show only within its outline (not for a group). |
| `view` | `[w, h]`: the size what is inside was drawn for, like an SVG's viewBox. Left out: the holder's own `w` and `h`. In the example the ball was squashed from 120 to 84 high, and its shade with it. |
| `pivot` | The point it turns and slants around, as a part of its box: `[0,0]` top left, `[1,1]` bottom right. Left out: `[0.5,0.5]`, the middle, as today. May lie outside the box. |
| `name` | What people and, later, code call it. Free text. The same in every key that has the shape. |

Rules, checked in `Shape::check` with messages in the style of the others:

- Coordinates inside count from the top left corner of the holder's box, before the holder is turned. They do not change when the holder moves.
- **Ids are unique in a key at every depth**, not only next to each other. `Scene::check` walks all of them.
- A group needs at least one shape inside. `clip` and `pixels` (later kinds) and open paths cannot hold shapes. At most 32 levels deep. `view` numbers are above 0.
- `flip` and `skew` now work on every kind, not only `art`. `tint`, `tinted` and `tone` work on groups too, on all that is inside.
- `VERSION` stays 1.

## format.rs

- `placing(size)` is the one place that maps a shape's own coordinates to its holder's. Extend it with the pivot: scale to the box (flip around the middle of the box), then move the pivot point to 0, slant, turn, and move it to `[x + w * px, y + h * py]`. With the default pivot the result must be what it is today.
- `pub fn content(&self) -> Transform { self.placing(self.view.unwrap_or([self.w, self.h])) }`: from inside coordinates to the holder's.
- `path()`: build every kind's outline in the box's own coordinates and use `placing([w, h])` for the turn, or return early as today when `rot`, `skew` and `flip` are all unset. `Group` gives its box, like `Art`.
- `pub fn set_placing(&mut self, m: &Transform, size: [f32; 2])`: the way back. It takes a transform apart into `x, y, w, h, rot, skew, flip`. Move the arithmetic here from `Movie::shape` in `flash.rs`, which already does it, and let that call this. With a pivot, keep the pivot's part of the box and place the box so the point lands right.
- `set_box`: when it has shapes inside and no `view`, first set `view` to the old size, so they stretch along. When the new size equals `view`, drop `view`.
- `pub fn reframe(&mut self, x: f32, y: f32, w: f32, h: f32)`: gives it another box (in unturned coordinates) while everything drawn stays where it is. With `k = [self.w / view.w, self.h / view.h]`, what is inside moves by `(self.x - x) / k.x` (when flipped by `((x + w) - (self.x + self.w)) / k.x`) and `(self.y - y) / k.y`; the new view is `[w / k.x, h / k.y]`; a path's points move by `[self.x - x, self.y - y]`. A pivot that is set is recalculated so it stays at the same point. With no pivot set and a turn or slant, move the box afterwards so the drawing does not jump.
- `settle` (the box of a path fitted to its points) must move what is inside by the same amount.
- `pub fn every(shapes: &[Shape]) -> impl Iterator<Item = &Shape>`: all shapes at all depths, holders before what is in them. `pub fn find<'a>(shapes: &'a [Shape], id: &str) -> Option<&'a Shape>` and a mutable one. `Scene::art` and `parse` use `every`, so nested art files are found too.
- `to_text`: round numbers at every depth (`view` to 2 places, `pivot` to 3), and put each shape inside on a line of its own, indented two spaces more than its holder, as in the example.

## tween.rs

Take the pairing out of `shapes_at` into `fn pair(a: &[Shape], b: &[Shape], t: f32) -> Vec<Shape>` and use it at every depth:

- The same id among the same holder's shapes is the same thing. A shape that is inside a group in one key and outside it in the next is not matched: it fades. So editing commands group in every key at once (070).
- What is left pairs up in order, as today, but only plain shapes (`rect`, `ellipse`, `path`, `art`). A left-over group fades in or out.

In `between`:

- Two shapes of the same kind: mix `view` (a missing one counts as `[w, h]`; leave it out when both are missing) and `pivot` (missing: 0.5), and set `inside = pair(&a.inside, &b.inside, t)`. `name` comes from `a`.
- A group against another kind holds, as `art` does.
- `morph` makes a new outline and forgets everything else. When neither shape has anything inside, keep it exactly as it is, plus `blend` and `name`. When one has: morph copies with `rot` 0, giving box P; build the result with the mixed box M of `a` and `b`, the mixed `view` and `inside`; then `reframe` to P, set P's points, and set the mixed `rot`. Without this the inside would jump about as the outline changes.

## paint.rs

`Painter` gets a `tone: [f32; 6]` (multiply, then add; plain at first), applied to every colour drawn. `tint` with `tinted` t is the tone `1 - t` times, plus `tint * t`. An outer tone goes over an inner one: `mul = outer.mul * inner.mul`, `add = outer.mul * inner.add + outer.add`. Clamp only at the end.

`shape` becomes:

1. Nothing at opacity 0.
2. A shape with something inside that is partly see-through or has a blend mode is wrapped in `push` / `pop` and drawn at opacity 1. This is on purpose: a half see-through group does not show its own overlaps.
3. Fill. Then, if it holds shapes: `clip` with its outline (not for a group), set `self.view = self.content().then(&self.view)` and `self.scale` to the larger side of the new view's scaling, draw each shape inside, restore both, `unclip`. Then the outline.

Outlines of shapes inside stretch with their holder, as in Flash.

## Tests

In `format.rs` or `tween.rs`:

- The two examples above survive `to_text` and `parse`; the saved text has one shape per line. `examples/first-bounce` saves byte for byte as before.
- Errors: the same id at two depths; a group with a `fill`; an empty group; an open path with something inside. Each message names the shape.
- `placing` with no pivot equals the old formula for a few boxes with turn, slant and flip. With `pivot: [0, 0.5]` and `rot: 90` the left middle stays where it was.
- `set_placing(&s.placing(size), size)` gives `s` back within 0.01, with pivot, flip and slant.
- `reframe` on a turned and stretched group: a corner of a shape inside lands on the same point before and after.
- A group that moves 100 and turns 90 degrees: halfway, a corner of a shape inside is where turning 45 degrees around the pivot puts it, not on the straight line.
- A circle with a shade inside morphs to a square: at 0.01 and 0.99 the shade is within 2 units of where it is at 0 and 1.
- `step` test on `Painter::steps`: an ellipse with a shape inside gives Draw, Clip, Draw, Unclip, Draw.

In `strobe-gpu/tests/picture.rs`: a red circle holding a large blue square shows blue in the middle and the background outside the circle.

## The guide for agents

In the template's `scenes` skill: groups, `inside`, `view`, `pivot` and `name` with the arm example, and remove "groups" from the line that says what does not exist.

## Left out

Commands and selection (070), the window (080), masks made from a whole layer (180), pictures (040).

## When you are done

- Quick check while working: `cargo test -q -p strobe-player -p strobe-gpu` and `cargo test -q`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
