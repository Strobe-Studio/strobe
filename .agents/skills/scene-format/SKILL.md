---
name: scene-format
description: Use when changing the scene file format, adding a kind of shape or layer, or adding an editing command in strobe-core.
---

# Changing the scene format

The format is `crates/strobe-player/src/format.rs`. Files are small JSON that a person or an agent can read and edit by hand, so names are plain words and defaults are left out.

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
   A running game (`strobe-game`) keeps its own clocks and uses `play::beat` and `play::lay`; both draw through `Painter::contents`.
4. `strobe-core/src/editor.rs`: the command, with undo. One drag is one undo step.
5. The state sent to the window, and its type in `src/studio.ts`.
6. Tests: a round trip through JSON, a tween halfway, and the command followed by undo.
7. The format's description for agents, in the project template's skills. `examples/first-bounce` holds copies of them: run `STROBE_TIDY=1 cargo test -q -p strobe-core` once.
