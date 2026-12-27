# Text that shows a value
<!-- dangle: depends=200 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`{label}` in a text is replaced by a clip's setting or by game data, with a few ways to write a number. It carries out "Text that changes" in `docs/design/text-and-boards.md`.

Files: `crates/strobe-player/src/text.rs`, new `src/words.rs`, `src/settings.rs`, `src/paint.rs`; `crates/strobe-core/src/check.rs`; `crates/strobe-game/src/world.rs`, `tests/world.rs`; the template's `scenes` skill.

## The format

```json
{"id":"words","kind":"text","x":10,"y":10,"w":180,"h":40,"text":"{label}","style":"Button","fill":"#1f2430"}
{"id":"score","kind":"text","x":20,"y":20,"w":300,"h":30,"text":"Score {score:,}  {left:m:ss}","style":"Counter","fill":"#ffffff"}
```

A scene now uses its own `settings` (060 allows them there): their `value` is what the editor, a video and the first moment of a game show, and game code changes them.

```json
"settings":[{"name":"score","type":"number","value":12500},{"name":"left","type":"number","value":65}]
```

| Written | Value | Shows |
|---|---|---|
| `{score}` | 12500 | 12500 |
| `{score:,}` | 12500 | 12,500 |
| `{score:0000}` | 42 | 0042 |
| `{price:0.00}` | 4.5 | 4.50 |
| `{price:,0.00}` | 1234.5 | 1,234.50 |
| `{left:m:ss}` | 65.4 seconds | 1:05 |
| `{left:h:mm:ss}` | 3725 | 1:02:05 |
| `{{` and `}}` | | { and } |

- A name starts with a letter and holds letters, digits and `_`, as in 060. Capital letters matter.
- A plain number is written with at most 6 decimals and no zeros at the end; never with an exponent.
- `text`, `choice`: as they are. `yesno`: `yes` or `no`. `color`: its text. `picture`, `clip`, `sound`: not allowed in text.
- A number format on something that is no number is ignored. Rounding is half away from zero. Minus stays in front: `-0042`.
- A name nobody knows, and a `{` without its `}`, are shown as written.
- A value is not looked through again: a label that holds `{score}` shows those letters.

## Where a value comes from

```rust
pub enum Piece<'a> { Plain(&'a str), Value { name: &'a str, how: &'a str } }
/// Cuts a text into pieces.
pub fn pieces(text: &str) -> Vec<Piece<'_>>;
/// The words as they are shown. Borrowed when there is nothing to replace.
pub fn filled<'a>(text: &'a str, values: &Values, names: &Names) -> Cow<'a, str>;
pub type Names = BTreeMap<String, f64>;
```

1. The `Values` the `Painter` carries: in a clip those of the instance, as 060 made them. **In a scene the values of its own settings**, which `Painter::scene` now starts with. A clip does not see the scene's settings: pass them on with `"tie":{"set.score":"score"}`, or a clip could mean something else in each place.
2. `Library.names: Names`, the project's named values. It is empty until 385 fills it from `data/names.csv`.

Replace just before layout, after `tied`. The cache of 200 has the finished words as its key, so a score that stands still costs nothing. A text without `{` must not be copied.

Add `pub fn scene_with(&mut self, scene, frame, library, set: &Values)` to `Painter`: like `scene`, with values that win over the scene's own. **The running game** (500) draws the scene with the values that node 0 has now, and each clip with its own: `this.label = "Resume"` in code, or `set_value` on a scene, changes the words at once. Do it in the one place both ways of drawing share.

## Ties in scenes

Since a scene has values now, `tie` works directly in scenes too: `"tie":{"show":"debug"}`. `Scene::check` already compares ties with the file's own settings.

## Checks

- `Scene::check`: nothing new. A text with a name that is not a setting is no error there, because it sees one file only.
- `strobe check`: a name that is neither a setting of that file nor in `Library.names`: "library/Button.clip.json: the text words shows {lable}, but there is no such setting. Did you mean {label}?" The hint comes when a setting's name differs by at most 2 letters. Also a name of the wrong type.

## Tests

- `pieces`: `{a}`, `{a:0.0}`, `{{a}}`, `{ a }` (plain, since a name has no spaces), `{left:m:ss}` (the format may hold colons), a lone `{` at the end, 漢字 around a value.
- Every row of the table, and: 0, -5, 0.1 + 0.2 (0.3), 1e20, not-a-number (shows `?`).
- Precedence: a setting wins over a named value; a clip does not see the scene's settings; passing on works.
- An instance's label is on every frame of a button with `up`, `over` and `down`.
- `scene_with` gives another score than the file.
- In the running game: code sets a number setting of the scene and of a clip, and both texts change; a clip made with `add("Number", { set: { value: 25 } })` flies up with `to` and fades, its text with it.
- `strobe check` names the text and gives the hint.
- `strobe-gpu/tests/picture.rs`: two buttons with other labels differ, and a third equal to the first is the same pixel for pixel.
- Render a scene with three buttons and a score, and look at it.

## The guide for agents

In the `scenes` skill, under Text: the format table, where a value comes from, and "one Button clip with a `label`, not a clip per word". Say that the scene's own `settings` hold sample values for live data.

## Left out

Growing (220), typing (230, 235), reading `data/names.csv` (385), the names offered while typing (235), other languages' ways to write numbers, plural words.

## When you are done

- Quick check while working: `cargo test -q -p strobe-player`.
- Every new test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
