# Settings: one clip, filled in by each instance
<!-- dangle: depends=050 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A clip can list settings, such as a colour or an icon. Each instance keeps only what it changes. Shapes in the clip can be tied to a setting, and can be pinned to the clip's edges so a wider button keeps its corners. This plan does the format and the player. Editing them comes in 120, and showing text in step 3. It carries out "Settings: one button, many labels" in `docs/design/library.md`.

Files: `crates/strobe-player/src/format.rs`, new `settings.rs`, `tween.rs`, `paint.rs`, `lib.rs`; `crates/strobe-core/src/check.rs`, `editor.rs` (hits only), `project.rs` (reading files a setting names); the template's `scenes` skill.

## The format

In the clip, `library/Button.clip.json`:

```json
"size": [200, 60], "resize": "pins",
"labels": [{"at":1,"name":"up"},{"at":2,"name":"over"},{"at":3,"name":"down"}],
"settings": [
  {"name":"label","type":"text","value":"Button"},
  {"name":"color","type":"color","value":"#ffcf3f"},
  {"name":"strength","type":"number","value":1,"min":0,"max":1},
  {"name":"badge","type":"yesno","value":false},
  {"name":"mood","type":"choice","value":"calm","options":["calm","angry"]},
  {"name":"icon","type":"clip","value":null}],
```

Shapes in that clip:

```json
{"id":"back","kind":"rect","x":0,"y":0,"w":200,"h":60,"fill":"#ffcf3f","tie":{"fill":"color","opacity":"strength"},"pin":["left","right","top","bottom"]}
{"id":"icon","kind":"clip","src":"library/Star.clip.json","x":10,"y":10,"w":40,"h":40,"tie":{"src":"icon"},"pin":["left"]}
{"id":"dot","kind":"ellipse","x":184,"y":-6,"w":22,"h":22,"fill":"#ef4444","tie":{"show":"badge"},"pin":["right","top"]}
{"id":"brows","kind":"path","x":90,"y":20,"w":20,"h":6,"points":[[0,0],[10,6],[20,0]],"stroke":"#1f2430","tie":{"show":"mood=angry"}}
```

An instance, in a scene or in another clip:

```json
{"id":"shape-9","kind":"clip","src":"library/Button.clip.json","name":"playButton","x":540,"y":600,"w":260,"h":60,"set":{"color":"#22c55e","icon":"library/Play.clip.json"}}
{"id":"ok","kind":"clip","src":"library/Button.clip.json","x":20,"y":200,"w":200,"h":60,"tie":{"set.label":"okLabel","set.color":"color"}}
```

**`settings`** on `Scene`: a list, in the order Properties shows them.

| `type` | `value` |
|---|---|
| `text` | text. Kept and passed on; nothing shows it until step 3. |
| `number` | a number; `min` and `max` may be given |
| `yesno` | `true` or `false` |
| `color` | a colour such as `#ff8800` |
| `choice` | one of `options` (at least one) |
| `picture`, `clip`, `sound` | a file in the project (`.png`, `.clip.json`, a sound), or `null` for nothing |

A name starts with a letter and holds letters, digits and `_`, because code uses it as a property. Not allowed, because clips have them already: `x y w h scale turn alpha visible frame name scene parent play stop goto on sound start update set`. Names are unique in the clip. The value must fit the type.

**`set`** on an instance: name to value. Only what differs from the clip's own value.

**`tie`** on any shape: which part of it follows which setting of the clip it is in. The fixed value stays in the file beside it, for tools and for reading.

| Tie | Setting's type | What it does |
|---|---|---|
| `fill`, `stroke` | `color` | takes the colour, keeping the see-through part of its own colour |
| `opacity` | `number` | 0 to 1, multiplied with its own |
| `show` | `yesno`; or `"name=option"` for a `choice` | drawn only when yes, or when that option is chosen |
| `src` | `picture` on `pixels`, `clip` on `clip` | another file; `null` draws nothing |
| `set.<name>` | the same type | on an instance: passes the setting on to the clip inside |

**`pin`** and **`resize`**: left out, an instance with another size stretches the whole clip, as a picture would. With `"resize": "pins"` on the clip, it is laid out again instead: each shape directly on a layer (not those inside others) keeps its distance to the edges it names. Both `left` and `right`: it gets wider. One of them: it keeps its width and moves with that edge. Neither: it keeps its width, and its middle stays at the same part of the clip's width. The same goes for `top` and `bottom`. A size never gets below 0.

All fields are left out of files that do not use them. `VERSION` stays 1. A scene may have settings in its file, but they have no use yet.

## The player: settings.rs

```rust
pub type Values = BTreeMap<String, serde_json::Value>;
/// What a clip's settings are for one instance: the clip's own values, then the instance's set, then what
/// is passed on from the clip around it. A value of the wrong type or an unknown name is ignored.
pub fn values(clip: &Scene, instance: &Shape, around: &Values) -> Values
/// The shape with its ties filled in. None when it is not to be seen.
pub fn tied<'a>(s: &'a Shape, values: &Values) -> Option<Cow<'a, Shape>>
/// Where a pinned shape goes when its clip is shown at another size.
pub fn pinned(s: &Shape, from: [f32; 2], to: [f32; 2]) -> Shape
```

- `pinned` uses `set_box`, so points and what is inside go along.
- `Painter` carries the current `Values` (empty in a scene). For each shape, after the tween: `pinned` (only directly on a layer of a clip with `resize: pins`), then `tied`, then draw. So a tie wins over a tween and holds in every frame: `up`, `over` and `down` show the same thing.
- An instance of a clip with pins draws through `placing([w, h])` instead of `placing(clip.size)`. Tween `w` and `h` as usual.
- Shapes with no tie must not be copied, and an instance of a clip with no settings must not build a map: long animations have thousands of them.
- `tween.rs`: `tie`, `pin` and `set` come from the first key. A number or a colour in both sets is not mixed.
- Put the choice of shapes on a clip's frame (visible layers, tween, pins, ties) in one function that the painter and the editor's pointer hits both use.

Files named by a `set` value or a setting's default are part of what a scene uses: `Scene::pictures()`, `clips()` and the reading of files must include them, in the instance and in the clip, and loops through them are found too.

## Checks

In `Scene::check`, which sees one file: names, types, defaults, `options`, ties to names that the file's own `settings` do not have, ties of the wrong type, unknown tie parts, unknown pin edges. In `strobe check`, which sees them all: a `set` or `set.x` whose clip has no such setting, or of another type: "scenes/menu.scene.json: playButton sets colour, but Button has no such setting".

## Tests

- Round trips of the examples. Errors for: `"name":"play"`, a number setting with text, `tie` to a missing setting, `"pin":["middle"]`.
- `values`: own, set, passed on, wrong type falls back to the clip's own.
- Each row of the tie table. `src` to `null` draws nothing.
- Every frame of the button shows the instance's colour.
- `pinned`: the four shapes above at 260 by 60: back 260 wide, icon still at 10, dot at 244, brows with their middle at 130.
- A dialog clip that passes `okLabel` and `color` to the button inside it.
- In `strobe-gpu/tests/picture.rs`: two instances of one clip with different colours.
- Render a scene with three buttons of different widths and colours and look at the corners.

## The guide for agents

In the `scenes` skill, a part "Settings" with the button, the two tables in short, and the advice: one clip with settings, not ten copies.

## Left out

`{label}` in text and growing to fit it (step 3), commands and fields (120), playing a `sound` setting, code and typed properties (step 8).

## When you are done

- Quick check while working: `cargo test -q`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
