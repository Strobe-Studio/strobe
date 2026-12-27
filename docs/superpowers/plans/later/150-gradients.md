# Gradient fills: the format and drawing them
<!-- dangle: depends=145 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A shape's fill can be a gradient. This plan does the format, the tween, the drawing and one command. Editing it on the stage and the colour panel come in 155.

Files: `crates/strobe-player/src/format.rs`, new `fill.rs`, `tween.rs`, `paint.rs`, `settings.rs`; `crates/strobe-core/src/editor.rs`; `src/studio.ts` (types); `src/properties.tsx` only so it still compiles; the template's `scenes` skill.

## The format

`fill` is a colour, as today, or an object:

```json
{"id":"sky","kind":"rect","x":0,"y":0,"w":1280,"h":560,"fill":{"type":"linear","from":[0.5,0],"to":[0.5,1],"stops":[[0,"#38bdf8"],[1,"#fde7c3"]]}}
{"id":"ball","kind":"ellipse","x":500,"y":140,"w":120,"h":120,"fill":{"type":"radial","from":[0.35,0.3],"to":[1,0.5],"stops":[[0,"#fca5a5"],[0.6,"#ef4444"],[1,"#b91c1c"]]}}
```

- `from` and `to` are parts of the shape's box, like `pivot`: `[0,0]` is the top left corner, `[1,1]` the bottom right. They may lie outside it. So the gradient moves, turns, slants and stretches with the shape.
- `linear`: the colour runs along the line from `from` to `to`, and is the same across it, at right angles in the box's real size `[w, h]`.
- `radial`: `from` is the middle and `to` is a point on the outer edge. A true circle in the box's real size.
- `stops`: at least 2, `[where from 0 to 1, colour]`, sorted on reading. Before the first and after the last the colour stays.
- `stroke` stays a plain colour. `VERSION` stays 1. Colour fills are written as before, as text.

In Rust, `fill.rs`:

```rust
#[derive(Clone, Debug, PartialEq)]
pub enum Fill { Flat(String), Gradient(Box<Gradient>) }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gradient { #[serde(rename = "type")] pub kind: Shade, pub from: [f32; 2], pub to: [f32; 2], pub stops: Vec<(f32, String)> }
```

(There is an `art::Gradient` with a transform in it; keep the two apart by module.) Write `Deserialize` for `Fill` by hand: read a `serde_json::Value`, text gives `Flat`, an object goes to `Gradient`. An `untagged` enum would answer every mistake with "did not match any variant", which helps nobody. Add `From<&str>` and `fn flat(&self) -> Option<&str>`, since many places and tests use a plain colour. `Shape.fill` becomes `Option<Fill>`.

Checks: unknown colour, fewer than 2 stops, a place outside 0 to 1, numbers over 100 in `from` and `to`. `to_text` rounds places to 3 decimals.

## Tween

In `between`:

- Two colours: as today. Nothing against something fades in, also for a gradient (the same gradient with every alpha at 0).
- A colour against a gradient: the colour counts as that gradient with all its stops in the one colour.
- Two gradients of one type: mix `from`, `to` and the stops. With stops at other places, first give both the places of both, each filled in from its own colours.
- Linear against radial: the first until halfway, then the second.

`morph` keeps working, since the places are parts of the box.

## Drawing

`Painter::fill` stays for plain colours. New `fn fill_with(&mut self, path, fill: &Fill, shape: &Shape)`. For a gradient: take `from` and `to` to the box's real size (`[from.x * w, from.y * h]`). The transform from box coordinates to the gradient's own is, for `linear`, the one that puts `from` on 0 and `to` on 1 along x; for `radial`, the one that puts `from` on the origin and makes the distance to `to` 1. `art::gradient` builds the same kind of transform. The path is already placed, so go back through `placing([w, h])`'s inverse first. Then the existing machinery does the rest: `self.ramp(&stops)` and the vertex's `grad`, as in `Painter::art`. Tone and opacity go into the stops' colours. When `from` and `to` are the same point, use the last colour.

`settings.rs`: a colour tied to `fill` replaces a gradient by a plain colour. Say that in the guide.

## The editor

`Command::Style`'s `fill` takes a colour, `"none"`, or a gradient object. `state().style.fill` sends the same. In `src/studio.ts`: `type Gradient = { type: "linear" | "radial"; from: [number, number]; to: [number, number]; stops: [number, string][] }` and `fill: string | Gradient | null`. Until 155, Properties shows the word "Gradient" beside a swatch of its first colour, and choosing a colour replaces it.

## Tests

- Round trip of the examples; a scene with colours saves byte for byte the same. Messages for `"type":"conic"`, one stop, and `"red"` name the shape and the mistake.
- Tween: colour to gradient halfway; 2 stops to 3; linear to radial at 0.4 and 0.6; nothing to gradient.
- In `strobe-gpu/tests/picture.rs`: a black to white line across 64 pixels is within 3 of `x * 4`; on a shape turned 90 degrees it runs downwards; a diagonal one on a 64 by 16 box has equal colours at right angles to its line; a radial one is the last colour outside its circle.
- Render the two examples and look at them.

## The guide for agents

In the `scenes` skill, under Shapes: the two examples and one line on `from` and `to`.

## Left out

The gradient tool and the colour panel (155), gradient outlines, oval gradients, pictures as fills (use a picture inside the shape).

## When you are done

- Quick check while working: `cargo test -q`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
