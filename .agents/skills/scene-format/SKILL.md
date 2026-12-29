---
name: scene-format
description: Use when changing the scene file format, adding a kind of shape or layer, or adding an editing command in strobe-core.
---

# Changing the scene format

The format is `crates/strobe-player/src/format.rs`. Files are YAML that a person or an agent can read and edit by hand, so names are plain words and defaults are left out. `strobe-player` reads only JSON; `scene_text.rs` of `strobe-core` turns YAML into it and writes the files, with a line for each shape and the comments kept. Old `.scene.json` and `.clip.json` files stay JSON when saved.

## Rules

- A file made today must open in every later version. New fields get a default and `skip_serializing_if`, so old files stay the same byte for byte when saved.
- `deny_unknown_fields` stays on: a typing mistake by an agent should be an error with a clear message, not a silent loss.
- When the meaning of an old field changes, raise `VERSION` and convert when reading. Add an old file as a test.
- The same shape id in two keys means the same thing at two moments. That is what makes tweens work, so never renumber ids.
- Frames count from 1. The first layer and first shape are at the back.
- Paths inside a file are from the project's folder, with `/`, and may not leave it.

## Adding something

1. `format.rs`: the field, its default, and its check in `Scene`'s validation.
2. `tween.rs`: what happens between two keys.
3. `paint.rs` or `art.rs`: how it is drawn. Editor, video export and web must look the same, so draw it only here.
   What a clip's instance shows is worked out in `play::open` (layers, tween, pins, ties), which drawing and pointer hits share.
   A text's `{name}` is replaced in `words.rs`, just before the text is laid out (`Library::lay_with`), with the settings that the painter carries.
   A running game (`strobe-game`) keeps its own clocks and uses `play::beat` and `play::lay`; both draw through `Painter::contents`.
4. `strobe-core/src/scene_text.rs`: a new list whose entries each get a line goes into `ROWS`. A new field needs nothing.
5. `strobe-core/src/editor.rs`: the command, with undo. One drag is one undo step.
6. The state sent to the window, and its type in `src/studio.ts`.
7. Tests: a round trip through JSON and through `scene_text`, a tween halfway, and the command followed by undo.
8. The format's description for agents, in the project template's skills. Its examples are in the form Strobe writes; `examples.rs` reads them. `examples/first-bounce` holds copies of them: run `STROBE_TIDY=1 cargo test -q -p strobe-core` once.
