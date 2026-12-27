# Scenes and clips are saved as YAML, and old projects changed over
<!-- dangle: depends=056 -->

Read first: `AGENTS.md`, `docs/design/settings.md` ("Scenes, clips and boards"), `crates/strobe-core/src/scene_text.rs` (056), `editor.rs`, `project.rs` (`Together`), `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

New scenes and clips are `.yaml`. The window saves them in one steady form and keeps comments. `strobe to-yaml` changes a whole project over.

Files: `crates/strobe-core/src/scene_text.rs`, `project.rs`, `editor.rs`, `yaml.rs` (quoting shared); `crates/strobe-cli/src/main.rs`, new `src/to_yaml.rs`, `src/flash.rs`, `flash/library.rs`; `ext/strobe-native/src/lib.rs`; new `crates/strobe-cli/tests/to_yaml.rs`, `crates/strobe-core/tests/scene_text.rs`.

## The form

```yaml
strobe: 1
name: Arm
size: [1280, 720]
fps: 24
length: 24
background: "#ffffff"
audio:
  - {src: audio/bounce.wav, at: 13}
captions:
  - {at: 1, text: Look out!}
layers:
  - id: layer-1
    name: Arm
    keys:
      - at: 1
        tween: smooth
        shapes:
          - {id: shadow, kind: ellipse, x: 380, y: 400, w: 160, h: 20, fill: "#00000033"}
          - id: arm
            kind: group
            x: 400
            y: 200
            w: 120
            h: 60
            rot: -30
            pivot: [0, 0.5]
            inside:
              - {id: sleeve, kind: rect, x: 0, y: 10, w: 80, h: 40, fill: "#3b82f6"}
              - {id: hand, kind: ellipse, x: 70, y: 5, w: 50, h: 50, fill: "#fca5a5"}
```

- **One line for each shape,** so a comparison shows what changed. Only a shape that holds others is written over several lines, so that no line ends in a row of brackets.
- Fields in the order `to_text` has now, and left out in the same cases. Numbers rounded as now, without `.0`, never with an exponent. An empty list is `[]`.
- Words without quotes where YAML allows it; else quotes, by the function of `yaml.rs`.
- `pub fn write(path: &str, scene: &Scene, notes: &Notes) -> String` gives JSON for a `.json` path and this for `.yaml`. **A file keeps its form:** an old scene stays JSON until its project is changed over.

## Comments

A person or an agent may write comments into a scene; saving in the window must not lose them. `Notes::of(text)` collects them when a file is opened, and `write` puts them back:

- A comment on lines of its own belongs to what comes next; one at the end of a line to that line. Those before the first field stay at the top, those after the last at the end.
- What they belong to is found again by layer `id`, the key's `at`, and the shape's `id` with its holders. A key that was moved in time is found by its position when the number of keys is the same.
- What is gone takes its comment along, and undo brings both back.
- Everything that writes scenes goes this way: the editor, `Together` (renaming a clip), later plans.

## Changing a project over

```sh
strobe to-yaml            # in the project's folder
strobe to-yaml --try      # says what would change
```

1. Every `.scene.json` and `.clip.json` is read, written as `.yaml`, read back and compared. One that cannot be read stops everything, with its name.
2. Every mention follows: `src`, `set` and settings in scenes; and in `.ts`, `.md`, `.csv`, `.json` and `.yaml` of the project, wherever the path or the file's name with its ending stands and that file was changed over. Guides in `.agents/` and `AGENTS.md` too.
3. Through `Together`: all or nothing, and a file changed meanwhile stops it. Old files go last.
4. It says: "Changed 41 clips and 3 scenes to YAML, and 12 mentions in 5 other files." A second run: "Nothing to change."

It is an entry in `TOOLS` when 067 is there; else 067 takes it up. 563 adds play scripts to it.

New files (a new project, New scene, the import from Flash) are `.yaml` from now on. The import's tests that compare kept text follow.

## Tests

- 2,000 scenes made by chance with a fixed seed, with groups in groups and awkward words (`no`, `1.10`, `a: b`, ` #`, "é", line breaks): written and read back equal; written again, the same bytes.
- Every scene of the example: opened and saved without a change, the same bytes.
- Comments: at each place named above; after moving a shape, deleting it, undo, moving a key, renaming a clip.
- A change to one shape changes one line of the file.
- `to-yaml`: the example project; names in code, documents and tables; a file that cannot be read; a file changed meanwhile; twice. Before and after, `strobe render` gives the same picture and `strobe play` the same result.
- The window: open, change, save, picture; New scene makes `.scene.yaml`. An old `.json` scene is still saved as JSON.
- Print the size and time for a scene of about 600 KB.

## Left out

Guides, the example in the repository (058), boards (260), what a finished game contains (410: JSON, as before).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test scene_text && cargo test -q -p strobe-cli --test to_yaml`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
