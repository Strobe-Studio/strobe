# Packing a project into game.strobe
<!-- dangle: depends=400,063 -->

Read first: `AGENTS.md`, `docs/design/publish.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`strobe publish <folder> --to strobe` turns a project into one `game.strobe` and says what is in it. New crate `crates/strobe-publish` (AGPL-3.0-only), which plans 460, 480 and 490 extend.

Files: new `crates/strobe-publish/Cargo.toml`, `src/lib.rs`, `src/collect.rs`, `tests/collect.rs`; `crates/strobe-cli/Cargo.toml`, `src/main.rs`; `crates/strobe-core/src/project.rs` (hiding `published/`), `settings.rs` (062); `README.md` (the command).

Dependencies: `strobe-core`, `strobe-player`, `strobe-pack`, `strobe-fonts`, `strobe-sound`, `serde`, `serde_json`.

## Settings in strobe.yaml

```yaml
strobe: 1
name: First bounce
game:
  start: scenes/title.scene.yaml
  id: first-bounce
  step: 60
  icon: library/icon.png
```

`game` and everything in it may be left out. **One entry each in `SETTINGS`,** only for the project: `game.start`, `game.id`, `game.step`, `game.icon`. The checks, `strobe settings`, MCP and the Preferences page follow from that; a wrong name inside `game` is told by the engine with its line, and here it stops the packing. `pub fn game(settings: &Settings) -> Result<Game, String>` in `strobe-publish` gathers them. The packed index holds what the player needs, as JSON as before: **no crate that ships in a game reads YAML.** The command is an entry `publish` in `TOOLS` (067), not `front`.

- `start` left out: `scenes/main.scene.yaml`, else `scenes/title.scene.yaml`, else the first scene by path. No scene: "There is no scene to publish. Make one first."
- `id` left out: `slug(name)`. Given: only small letters, digits and dashes.
- `step`: 10 to 240, else an error.

## Collecting

```rust
pub struct Packed { pub bytes: Vec<u8>, pub report: Report, pub index: strobe_pack::Index }
#[derive(Serialize)] pub struct Report { pub size: u64, pub files: Vec<Used>, pub left_out: Vec<String>, pub warnings: Vec<String> }
#[derive(Serialize)] pub struct Used { pub path: String, pub size: u64 }
pub fn pack(project: &Project) -> Result<Packed, String>
```

What goes in:

1. **Every scene** in `scenes/` (code may go to any of them).
2. **What scenes and clips name**: clips at every depth, art, pictures, `set` values and defaults that are files, sounds, fonts, brushes that lines name (`brushes/*.brush.yaml`, 174; not `brushes/widths.yaml`). Use the functions the editor uses for reading a scene's library (`Scene::art`, `clips`, `pictures` and what later plans added); do not write a second walk through shapes. For text (415 changes this for games whose text never changes): `fonts/styles.yaml` and the fonts its used styles name, made smaller by `strobe-fonts` (`needed` and `thin`, plan 250; use its result as it is). For sounds: the settings file beside each (`bounce.wav.yaml`, plan 300). For a `.mid` (340, 350): the song, its settings, and one `music/instruments.sf2` from `bank::needed` for all songs together, only when a track plays a real instrument. `data/names.csv` and the tables it needs, when a text shows a named value (385).
   **Songs** (`music/*.song.yaml`, 341) are packed worked out: `Song` and `SongTuning` as small JSON, without marks, locks and comments.
   **Everything else that is YAML in the project** (scenes, clips, layered sounds of 302 with the recordings they name, maps, text styles, brushes, what lies beside a sound) goes in as the compact JSON of its value. All keep their path, so nothing that names them changes. No YAML goes into a pack; a test looks. `needed` of 350 counts their instruments too, and a song that a broken bar stops from being whole is told by `strobe check` before publishing.
3. **All clips in `library/`** once there is any code in the project (`.ts` in `library/`, `scenes/` or `logic/`), because code can add them by name. Without code, only those that are used. The same for `audio/`, `music/`, `data/` and `levels/`.
4. Code itself: plan 525 adds it. Until then a project with `.ts` files gets the warning "Code is left out: this version of Strobe cannot publish it yet."

Left out, and listed in `left_out` when they lie in `library/`, `audio/`, `fonts/`, `art/` and are not used. Files elsewhere are not mentioned.

Checks before packing: run `strobe_core::check`. A scene that does not load, or a file that is missing, stops with that line. Dead links in documents do not.

**In what form.** Scenes and clips: parse, drop what is only for editing, and write with `to_text`; then take out the line breaks with `serde_json` (parse to `Value`, write compact), so numbers and order stay. Dropped: guide layers, the saved grid and guides, marks such as Reference and Final. Look in `format.rs` for such fields as they are when you do this. A layer hidden in the editor stays, as it is hidden in the picture too. SVG as it is. PNG, MP3, OGG, FLAC, fonts in WOFF2: `packed: true`. WAV over 200 KB: a warning that names it, "is large: 4.1 MB. An MP3 or OGG would be about a tenth."

**In what order.** `first`: the start scene, the clips it shows on frame 1 or anywhere (at every depth), and the art and pictures of its first 2 seconds. Then `rest`: the start scene's sounds, by the frame they start on; the rest of the start scene's art by the frame it first shows on; then the other scenes by path with what is new in each; then what code may use. Every file once. To know when art first shows, go through the keys of each layer in order of `at`: cheap, and exact enough.

A fact to use: The Ultimate Showdown has 911 drawings, 15.6 MB as text and 4.9 MB packed together. Packing it must take under 10 seconds in a release build.

## The command

`strobe publish [folder] --to strobe [--out <file>]`. Default: `published/game.strobe` in the project. Write through a temporary file next to it and rename, so nobody serves half a game. Print:

```
published/game.strobe   46 KB
  scenes/first-bounce.scene.yaml   2 KB
  audio/bounce.wav                44 KB
Left out, because nothing uses them: library/old.svg
```

At most the ten largest files, then "and 901 more". `--json` prints the report as JSON instead. `main.rs` reads options in one loop today that expects numbers; let `--to` and `--out` take words without breaking `render`'s `--to 48`.

`published/` is never listed: leave it out of `Project::list` when it lies in the project's own folder, as `target` is, and add it to the project template's `.gitignore` if there is one.

## Tests

- `examples/first-bounce` packs; the names, the start scene, the size `[1280, 720]`, `ready` = 1; the sound is in the second part.
- A project made in a temporary folder with two scenes, a clip in a clip, a loose SVG and a loose WAV: everything used is in once, the loose ones are in `left_out`; with a file `library/Ball.ts` they are packed.
- Reading the packed scene with `Scene::parse` gives the same drawing at every frame as the file in the project (compare `shapes_at` for each layer).
- `start` by each of its three rules; a bad `id`; `"gmae"` beside `name` is ignored; `"stat"` inside `game` is an error.
- Packing twice gives the same bytes.
- The command line test (see `crates/strobe-cli/tests/check.rs` for the way): file is there, output has the sizes, a second run replaces it, a missing drawing makes it fail with the file's name.
- By hand, not in the gate: pack a **copy** of `~/Projects/ultimate-showdown` if it exists on this computer. Expect about 6.2 MB. Say what you got.

## Left out

Web pages, programs, code, making sounds or pictures smaller, the window.

## When you are done

- Quick check while working: `cargo test -q -p strobe-publish -p strobe-cli`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
