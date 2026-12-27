# Draw clipping, see-through layers and blend modes

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`strobe-gpu` draws one list of triangles in one pass today. It has no clipping, no layers, no blend modes and no pictures. This plan gives `Painter` a list of steps and teaches `Board` to follow it, then uses it for one new field: `blend` on a shape. Groups (030), pictures (040) and clips (050) build on these steps. It carries out "Every shape and group has an opacity and a blend mode" in `docs/design/library.md`.

Files: `crates/strobe-player/src/format.rs`, `tween.rs`, `paint.rs`, `lib.rs`; `crates/strobe-gpu/src/lib.rs`, new `src/layer.wgsl`, new `tests/picture.rs`, `Cargo.toml`; the project template's `scenes` skill.

## The format

A shape may have `"blend"`. Left out means `normal`. `VERSION` stays 1: old files do not have the field.

```json
{"id":"shade","kind":"ellipse","x":510,"y":160,"w":80,"h":80,"fill":"#ff000080","opacity":0.8,"blend":"multiply"}
```

Values: `normal`, `multiply`, `screen`, `overlay`, `hard` (hard light), `darken`, `lighten`, `add`, `subtract`, `difference`.

In `format.rs`, next to `Ease`: `pub enum Blend` with those variants in that order, `#[default] Normal`, deriving `Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize` and `rename_all = "lowercase"`. The order matters: the shader uses the number. On `Shape`: `#[serde(default, skip_serializing_if = "is_normal")] pub blend: Blend`. Add it to `Shape::new`.

In `tween.rs`, `between` keeps `a`'s blend mode. In the `morph` branch copy it over, since `morph` makes a new shape.

## The painter's steps

In `paint.rs`:

```rust
/// What the graphics card does, in order. Ranges are of the mesh's indices.
#[derive(Clone, Debug, PartialEq)]
pub enum Step {
    Draw(Range<u32>),
    /// From here on, only what is within these triangles shows. Unclip has the same range and ends it.
    Clip(Range<u32>), Unclip(Range<u32>),
    /// What follows is drawn by itself, then laid over the rest as one picture.
    Push { opacity: f32, blend: Blend }, Pop,
}
```

`Painter` gets `pub steps: Vec<Step>`, `drawn: u32` (how many indices are already in a step) and `clips: Vec<Range<u32>>`. `begin` clears all three. New methods:

- `pub fn finish(&mut self)`: puts the indices since `drawn` in a `Draw` step, if there are any. `Board::draw` calls it first.
- `pub fn clip(&mut self, outline: impl FnOnce(&mut Self))`: `finish`, run `outline` (it draws the clipping outline with `fill`), take the new indices as the range, push `Clip(range)` and remember it in `clips`. Several overlapping outlines in one `clip` mean their union. `outline` may not call `clip` or `push`.
- `pub fn unclip(&mut self)`: `finish`, pop `clips`, push `Unclip`.
- `pub fn push(&mut self, opacity: f32, blend: Blend)` and `pub fn pop(&mut self)`: `finish`, then the step.

A clip begun inside a push must end inside it, and the other way round.

In `Painter::shape`: when `s.blend != Blend::Normal`, call `push(s.opacity, s.blend)`, draw the shape with opacity 1 and normal blend, and `pop()`. A normal shape draws exactly as today (its opacity multiplies fill and outline), so old scenes look the same and cost the same.

## The board

This design was tried on wgpu 30 and works; the numbers in the tests come from it. Each level (the picture itself, and one for each push inside another) has three textures of the view's size: `smooth` (4 samples, the board's format), `mask` (4 samples, `Stencil8`) and `flat` (1 sample, `RENDER_ATTACHMENT | TEXTURE_BINDING`). They are kept between pictures and dropped when the size changes. Level 0 always exists; the others only once a scene needs them.

Pipelines, all with 4 samples and stencil compare `Equal`, `fail_op` and `depth_fail_op` `Keep`:

| Pipeline | Shader | Writes colour | Stencil `pass_op` |
|---|---|---|---|
| `draw` | board.wgsl, `ALPHA_BLENDING` | yes | `Keep` |
| `clip` | board.wgsl | `ColorWrites::empty()` | `IncrementClamp` |
| `unclip` | board.wgsl | `ColorWrites::empty()` | `DecrementClamp` |
| `over` | layer.wgsl, `PREMULTIPLIED_ALPHA_BLENDING`, no vertex buffer | yes | `Keep` |

The first three share one bind group layout made by hand (the ramps texture, `Float { filterable: false }`), so one bind group fits all; a layout from `layout: None` belongs to a single pipeline. `DepthStencilState` needs `depth_write_enabled: None, depth_compare: None`. Keep the ramps code as it is.

The stencil holds how many clips a pixel is inside. Drawing at clip depth n uses reference n. `Clip` draws with reference n and raises it to n + 1; `Unclip` draws the same triangles with reference n + 1 and lowers it. `Equal` makes overlapping triangles count once.

The loop, in place of today's single pass:

```rust
// One pass runs until a layer begins or ends.
let (mut open, mut depths, mut fresh, mut i, mut n) = (vec![], vec![0u32], true, 0, 0);
loop {
    let level = depths.len() - 1;
    let end = steps[i..].iter().position(|s| matches!(s, Step::Push { .. } | Step::Pop)).map_or(steps.len(), |k| i + k);
    let resolve = match steps.get(end) {
        None => Some(target),
        Some(Step::Push { blend: Blend::Normal, .. }) => None,
        // A finished layer, or what a blend mode has to look at.
        _ => Some(&self.levels[level].flat),
    };
    // Pass on levels[level].smooth and .mask: Clear when fresh (level 0 to the back colour with alpha 1,
    // others to TRANSPARENT, the stencil to 0), otherwise Load. Discard at the end and before a Pop, otherwise Store.
    for s in &steps[i..end] {
        let depth = &mut depths[level];
        let (pipeline, range, at) = match s {
            Step::Draw(r) => (&self.draw, r, *depth),
            Step::Clip(r) => { *depth += 1; (&self.clip, r, *depth - 1) }
            Step::Unclip(r) => { *depth -= 1; (&self.unclip, r, *depth + 1) }
            _ => continue,
        };
        pass.set_pipeline(pipeline); pass.set_stencil_reference(at); pass.draw_indexed(range.clone(), 0, 0..1);
    }
    match steps.get(end) {
        None => break,
        Some(Step::Push { .. }) => { open.push(n); n += 1; depths.push(0); fresh = true; }
        Some(_) => {
            depths.pop();
            // A pass of its own on levels[level - 1] (Load, Store, no resolve target, because the shader
            // reads that level's flat): pipeline over, stencil reference depths[level - 1], draw(0..3, 0..1).
            fresh = false;
        }
    }
    i = end + 1;
}
```

`over`'s bind group: 0 the finished layer's `flat`, 1 the `flat` of the level below, 2 a uniform buffer with one 256-byte slot for each `Push` in order, holding `opacity: f32` and `blend: u32` (bind 16 bytes at `slot * 256`). An empty step list must still clear the target.

`layer.wgsl`:

```wgsl
struct Look { opacity: f32, blend: u32 }
@group(0) @binding(0) var layer: texture_2d<f32>;
@group(0) @binding(1) var below: texture_2d<f32>;
@group(0) @binding(2) var<uniform> look: Look;

@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f { return vec4f(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0, 1); }

fn hard(b: vec3f, s: vec3f) -> vec3f { return select(1.0 - 2.0 * (1.0 - b) * (1.0 - s), 2.0 * b * s, s <= vec3f(0.5)); }

fn mixed(b: vec3f, s: vec3f) -> vec3f {
  switch look.blend {
    case 1u: { return b * s; }
    case 2u: { return b + s - b * s; }
    case 3u: { return hard(s, b); }
    case 4u: { return hard(b, s); }
    case 5u: { return min(b, s); }
    case 6u: { return max(b, s); }
    case 7u: { return min(b + s, vec3f(1.0)); }
    case 8u: { return max(b - s, vec3f(0.0)); }
    case 9u: { return abs(b - s); }
    default: { return s; }
  }
}

// Layers hold colours already multiplied by their alpha.
@fragment fn fs(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let p = vec2i(at.xy);
  let s = textureLoad(layer, p, 0);
  if s.a <= 0.0 || look.blend == 0u { return s * look.opacity; }
  let b = textureLoad(below, p, 0);
  let cs = s.rgb / s.a;
  let cb = select(b.rgb / max(b.a, 1e-4), vec3f(0.0), b.a <= 0.0);
  return vec4f(mix(cs, mixed(cb, cs), b.a) * s.a, s.a) * look.opacity;
}
```

A layer costs about 0.7 ms at 1920 by 1920 on an RX 580. So use one only when it is needed: a blend mode, or (from 030 on) a group that is partly see-through.

## Tests

`crates/strobe-gpu/tests/picture.rs` (dev-dependency `pollster = "0.4"`; reading pixels back works as in `crates/strobe-cli/src/render.rs`). A helper draws a `Painter` on 64 by 64 white pixels and reads colours, allowing a difference of 1. With no graphics card the tests must fail, not pass quietly; the window tests need one as well.

1. `clips_nest_and_end`: clip to the square 10..50 and fill everything red; inside it clip to two overlapping squares, 20..40 and 30..60, and fill green; unclip; fill 12..14 grey; unclip; fill 0..4 green. Expect (2,2) green, (7,7) white, (15,40) red, (25,25), (35,35) and (48,48) green, (55,55) white, (13,13) grey.
2. `a_layer_is_seen_through_as_one`: grey (0.5) below, a push at opacity 0.5 with two overlapping red squares: where they overlap the colour is (191, 64, 64), the same as where only one is.
3. `blend_modes`: `[0.25, 0.5, 0.75]` below, grey 0.5 over it. Multiply (32, 64, 96), screen (160, 192, 223), overlay (64, 128, 191), darken (64, 128, 128), lighten (128, 128, 191), add (192, 255, 255), subtract (0, 0, 63), difference (64, 0, 63).
4. A scene with no blend mode makes exactly one `Draw` step.

In `strobe-player`: `blend` survives `to_text` and `parse`, a scene without it does not mention it, and `"blend": "burn"` is an error that lists the choices.

Draw `examples/first-bounce` frame 13 with `strobe render` before and after and compare the two pictures: they must be the same.

## The guide for agents

In `crates/strobe-core/template/.agents/skills/scenes/SKILL.md`, under Shapes, add `blend` and its values in one line. If `examples/first-bounce` holds a copy of the guides, update it the way `crates/strobe-core/tests/examples.rs` expects.

## Left out

Groups, pictures, a field for `blend` in the window (080), filters such as blur and shadow, Flash's `erase`, `alpha` and `invert` modes.

## When you are done

- Quick check while working: `cargo test -q -p strobe-player -p strobe-gpu`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
