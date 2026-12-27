# Scenes and clips are read from YAML
<!-- dangle: depends=062 -->

Read first: `AGENTS.md`, `docs/design/settings.md` ("Scenes, clips and boards"), `crates/strobe-core/src/yaml.rs` (062), `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`scenes/level-1.scene.yaml` and `library/Ball.clip.yaml` open, play, render and are checked like the `.json` files, which go on working. Nothing writes YAML scenes yet (057), and the guides stay as they are (058).

Files: `crates/strobe-core/src/yaml.rs`, new `src/scene_text.rs`, `src/project.rs`, `check.rs`, `live.rs`, `editor.rs`, `script.rs`; new `crates/strobe-player/src/names.rs`, `format.rs`, `settings.rs`; `crates/strobe-game/src/host.rs`, `world.rs`; `crates/strobe-code/src/modules.rs`, `play.rs`; `crates/strobe-cli/src/render.rs`, `flash/choices.rs`; `ext/strobe-native/src/lib.rs`; `src/tabs.ts`, `studio.ts`, `stage.tsx`; new `crates/strobe-core/tests/scene_text.rs`. Many files, one small change in most: the ending is asked for in one place.

## Reading, with the right line

```rust
// yaml.rs
/// The same content as JSON, with every value on the line where it stands in the YAML.
pub fn as_json(text: &str) -> Result<String, Wrong>;
// scene_text.rs
pub fn read(path: &str, text: &str) -> Result<Scene, String>;      // .json as it is; .yaml through as_json; then Scene::parse
```

`as_json` goes through the events of `saphyr-parser` and writes JSON. Before each value it adds line breaks until it is on the event's line. `Scene::parse` then says "at line 47" by itself, and stays as it is. **Tried:** a wrong `kind` on line 47 of a YAML scene was told as line 47. 668 KB with 10,514 lines took 35 ms, and reading the JSON 9 ms.

- Which plain words are numbers, yes or no, and nothing: the rules of `yaml::read`, shared, not written twice. Marks, tabs and names used twice are mistakes, as there.
- The column is left out of the message for YAML: it is not the one in the file.
- Three slips get a sentence of their own, before the reader's: a colour without quotes (`fill: #ef4444` begins a comment): "Line 12: a colour needs quotes: \"#ef4444\"."; a list with nothing after it (`shapes:`): "Line 9: shapes is empty. Write shapes: [].", also for `keys`, `layers` and `inside`; a name that is a number (`name: 2024`): "Line 2: write \"2024\" in quotes."
- `strobe-player` and `strobe-game` know no YAML. The test of 062 with `cargo tree` holds.

## One place for the endings

`names.rs` in `strobe-player`:

```rust
pub fn is_scene(path: &str) -> bool;                 // .scene.yaml, .scene.json; capital letters do not count
pub fn is_clip(path: &str) -> bool;
pub fn stem(path: &str) -> &str;                     // "library/hero/Arm.clip.yaml" gives "library/hero/Arm"
pub fn both(stem: &str, what: &str) -> [String; 2];  // .yaml first
```

Search for `.scene.json` and `.clip.json` in `crates/*/src`, `ext` and `src`, and use these wherever a path is judged, cut or put together. Code that makes a path out of a name (`goto: level-1`, `this.add("Ball")`, `count` in a play script) asks which file is there: `Files` gets `fn find(&mut self, stem: &str, what: &str) -> Option<String>`, and a game that is packed answers from its index. `src` in a scene names a file exactly and is never guessed. The import from Flash and New go on writing `.json` until 057.

**Both there:** `strobe check` says "library/Ball.clip.json and library/Ball.clip.yaml are the same clip twice. Keep one." Code gets the `.yaml`.

Messages say "a .clip.yaml file" where they said `.clip.json`. In the window: `kindOf` and the two other places through one function in `tabs.ts`.

**Saving a YAML scene in the window** is 057. Until then the editor opens it, and a change is refused in words: "This scene is YAML. This version of Strobe can show it but not save it."

## Tests

- Every `.json` scene and clip of the example project and of the engine's tests, written as YAML by a small writer in the test: `read` gives an equal `Scene`.
- 20 mistakes, each on a known line: a wrong kind, an unknown field, a missing field, a colour without quotes, an empty `shapes:`, a name used twice, a tab, brackets that are not closed. The line is right, or for a missing field that of its shape.
- A project with YAML clips in a JSON scene and the other way round: `strobe check` finds nothing, `strobe render` gives the same picture as with JSON alone, a game goes from one scene to the other and adds a clip by name.
- Both files there. A scene of 600 KB under 100 ms in a release build; print it.
- Window: open a YAML scene, picture.

## Left out

Writing (057), changing projects over (057), guides and examples (058), boards (260).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test scene_text`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
