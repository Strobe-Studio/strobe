# Pixel layers: PNG pictures among the shapes
<!-- dangle: depends=030 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A PNG in the project can be placed like any shape, alone or inside a vector shape that clips it. It is drawn sharp when small and smooth when large. It cannot be painted on yet. It carries out "A shape of kind `pixels` is a PNG in the project" in `docs/design/library.md`.

Files: `crates/strobe-player/Cargo.toml`, `format.rs`, `tween.rs`, `paint.rs`, `art.rs`, new `picture.rs`, `lib.rs`; `crates/strobe-gpu/src/lib.rs`, new `picture.wgsl`; `crates/strobe-core/src/project.rs`, `editor.rs` (only how files are read), `check.rs`; `crates/strobe-cli/src/render.rs` and `crates/strobe-export/src/lib.rs` (both name `Library`; `Job.art` holds one); the template's `scenes` skill.

## The format

```json
{"id":"face","kind":"ellipse","x":300,"y":100,"w":200,"h":240,"fill":"#fcd7b8","stroke":"#1f2430","inside":[
  {"id":"blush","kind":"pixels","src":"library/hero/blush.png","x":-10,"y":60,"w":220,"h":120,"blend":"multiply","opacity":0.7}]}
```

- `src` is a PNG inside the project, stretched to the box. Other file types are an error that says: "pixels need a .png file".
- `"crisp": true` keeps hard pixel edges when it is enlarged, for pixel art. Left out: smooth.
- `rot`, `skew`, `flip`, `pivot`, `opacity`, `blend`, `tint`, `tinted` and `tone` work as on `art`. `fill`, `stroke`, `points` and `inside` are errors.
- Between two keys with the same id: place, size, turn and colours are mixed. When `src` differs, the first picture stays until the next key but keeps moving.
- `VERSION` stays 1.

## The library of what a scene uses

`Library` is `HashMap<String, Arc<Art>>`. Make it a struct, because pictures join it now and clips in 050:

```rust
/// The files a scene uses, by the name the scene gives them.
#[derive(Clone, Default)]
pub struct Library { pub art: HashMap<String, Arc<Art>>, pub pictures: HashMap<String, Arc<Picture>> }
```

`Scene::art()` gives the names of SVG files only (`src` and `to` of `Kind::Art`), and a new `Scene::pictures()` gives those of `Kind::Pixels`; both look at every depth. Fix the callers the compiler finds: `Painter::art`, `hits` and `read_art` in `editor.rs`, `library` in `project.rs`, `check.rs`, `render.rs`, and `strobe-export`, whose `Camera` draws for the command and for the window's export.

`picture.rs`:

```rust
/// A PNG, ready for the graphics card.
pub struct Picture { pub size: [u32; 2],
    /// Colours multiplied by their alpha: the whole picture, then halves of it down to one pixel.
    pub levels: Vec<Vec<u8>> }
impl Picture { pub fn parse(bytes: &[u8]) -> Result<Picture, String> }
```

Use the `png` crate, version 0.18 (MIT or Apache-2.0, already in the download cache). `Decoder::new` takes a `Cursor`; set `Transformations::normalize_to_color8() | Transformations::ALPHA`; `output_buffer_size()` returns an `Option`. Turn grey, grey with alpha, and RGB into RGBA. Refuse more than 8192 pixels on a side with a message that says so. Each smaller level averages 2 by 2 pixels; an odd last row or column repeats.

`Project` gets `pub fn bytes(&self, path: &str) -> Result<(Vec<u8>, String), String>` beside `read`: the bytes and the stamp, through `resolve`, up to 64 MB. `read_art` in `editor.rs` reads pictures the same way as art: again only when the stamp has changed, so a picture painted in another app shows up by itself. When a file is missing the shape draws nothing.

`strobe check` already reports files that do not exist; it must do so for pictures and also try `Picture::parse` on them.

## Drawing

`Step` gets `Picture { range: Range<u32>, picture: usize, crisp: bool, opacity: f32, tone: [f32; 6] }`, and `Painter` gets `pub pictures: Vec<Arc<Picture>>`, cleared by `begin` and holding each one once (compare with `Arc::ptr_eq`). `Painter::shape` for `Kind::Pixels`: `finish()`, add four vertices (the corners through `placing([1.0, 1.0])` and the view; `grad` holds `[u, v, 0]`) and six indices, then the step. Its opacity goes straight into the step; only a blend mode needs `push`.

`Board`: a pipeline `picture` with the same vertices and stencil as `draw`, but `PREMULTIPLIED_ALPHA_BLENDING` and `picture.wgsl`. Bind group: the texture, a sampler (one linear with linear mip filter, one nearest), and a uniform slot of 256 bytes with `mul: vec4f` (red, green, blue, opacity) and `add: vec4f`.

```wgsl
let c = textureSample(picture, how, v.grad.xy);
if c.a <= 0.0 { return vec4f(0.0); }
let rgb = clamp(c.rgb / c.a * look.mul.rgb + look.add.rgb, vec3f(0.0), vec3f(1.0));
return vec4f(rgb * c.a, c.a) * look.mul.a;
```

`textureSample` must be called before the early return is taken in all cases (WGSL wants it in uniform control flow), so sample first, as above. Keep textures in a map from the `Arc`'s address to the `Arc` and its texture (holding the `Arc` keeps the address from being reused), and drop those not drawn for 120 pictures. Format `Rgba8Unorm`, clamp to edge, all levels uploaded.

## In the editor

Hitting a picture with the pointer: transform the point back through `placing([1, 1])`; it hits where the pixel's alpha is above 0.1. Handles and moving work as for art.

## Tests

- `picture.rs`: a 3 by 2 PNG written in the test with the same crate comes back with the right size, colours multiplied by alpha, and levels 3x2, 1x1. A broken file gives a readable error.
- `format.rs`: round trip of the example; `"src":"a.jpg"` and a `fill` are errors.
- `strobe-gpu/tests/picture.rs`: a 2 by 2 picture (red, green, blue, half see-through white) drawn 64 by 64 with `crisp` gives the four colours in the four quarters; inside a circle its corner shows the background; `tint` of half black halves the colours.
- `strobe-core` test: replacing the PNG on disk and calling the editor's refresh changes `Arc` in the library.
- Make a scene in a temporary project with the face example and look at it with `strobe render <scene> face.png --from 1`.

## The guide for agents

In the `scenes` skill: `pixels`, `crisp`, and one sentence: a picture has a set resolution, so make it at least as large as it will be shown.

## Left out

Placing a picture from the window (080), painting (a later step), JPG and WebP, warning about enlarged pictures.

## When you are done

- Quick check while working: `cargo test -q`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
