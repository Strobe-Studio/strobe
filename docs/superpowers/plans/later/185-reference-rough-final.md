# The mark: Reference, Rough or Final
<!-- dangle: depends=183 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md` (window work only) and `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A person marks each drawing so agents know what to do with it. Engine, command line and window together, because each part is small. It carries out "Each drawing is marked Reference, Rough or Final" in `docs/plan.md`.

Files: `crates/strobe-player/src/format.rs`, `paint.rs`; `crates/strobe-core/src/editor.rs`; `crates/strobe-cli/src/render.rs`, `main.rs`; `crates/strobe-export/src/lib.rs`, `camera.rs`, `tests/export.rs`; `src/studio.ts`, `src/properties.tsx`, `src/timeline.tsx`, `src/library.tsx` (from 100), `docs/design/window.md`; the template's `AGENTS.md` and its `scenes` and `drawing` skills; new `Mark.test.tsx`.

## The format

```json
{"strobe": 1, "name": "Ball", "mark": "rough", "size": [120, 120], ...}
{"id": "layer-6", "name": "Pose sketch", "mark": "reference", "keys": [ ... ]}
```

| `mark` | Agents | Finished work |
|---|---|---|
| left out | Not decided. Ask before redrawing. | shown |
| `reference` | Only shows what is meant. Look at it, do not change it. | never in it |
| `rough` | Redraw it, and keep the idea, the size, the timing and the ids. | shown |
| `final` | Leave it alone. | shown |

It stands on a scene or clip file, and on a layer, where it goes before the file's own. Both times it is written after `name`. A layer in a folder without a mark takes the folder's. `pub fn mark_of(scene: &Scene, layer: &Layer) -> Option<Mark>` says it in one place. The mark `rough` has nothing to do with a pencil line's roughness (156). `VERSION` stays 1. Other values are an error that lists the three.

## Reference is left out of finished work

`Painter` gets `pub finished: bool`, false at first. When true, layers whose mark is `reference` and instances of clips whose file is marked so draw nothing. `Camera` in `strobe-export` sets it from a new field of `Job`, so the window's export leaves references out like `strobe render`; `strobe render --references` shows them. The editor shows references while editing and while playing, since people time against them. A reference layer that is also a mask still masks.

## Commands and window

- `{"do":"mark","mark":"rough"}` marks the open file; with `"layer":"layer-6"` that layer; `"mark": null` removes it. Undo works.
- **Properties:** a section "AI" as in the mockup's clip view (`#clip`), with a menu "Finished": "Not decided", "Rough, redraw it", "Reference only", "Final, leave it". With nothing selected it is about the file; when a layer's name was clicked last, about that layer, and the section says which. Leave out "Made from"; it comes with the agents.
- **Timeline:** a layer with a mark of its own shows a small sign after its name: R (reference, purple as the mockup's guide track), ~ (rough, yellow) or a check (final, green), with the full words as its accessibility label. Right click on a layer: the four choices, one line each ("Mark as rough" and so on).
- **Library:** the same sign beside a clip's name.
- `strobe marks [folder]` prints one line for each marked file and layer: `rough  library/Ball.clip.json`, `reference  scenes/one.scene.json: Pose sketch`. Agents use it as their list of work.

## The guides

The template's `AGENTS.md` already has a rule about Final, Rough and Reference. Turn it into a short part "What you may change" with the table above in words and `strobe marks`, not a second rule beside it. `examples/first-bounce` holds the same guides: run the tests once with `STROBE_TIDY=1`. In `drawing`: when an agent redraws a rough clip, it leaves the mark at `rough`; only a person sets `final`.

## Tests

- Round trip; `mark_of` for file, layer and folder; `"mark":"done"` is an error.
- A scene with a red reference layer renders without red, and with `--references` shows it. The same for an instance of a reference clip.
- `strobe marks` on a small project (in `crates/strobe-cli/tests/`, the way `check.rs` there does it).
- Window: mark a clip as rough, see the sign in the Library, undo, picture.

## Left out

Marking PNG and SVG files (they have no place for it; put them in a clip), takes and approval, agents acting on marks.

## When you are done

- Quick check while working: `cargo test -q` and `scripts/hidden.sh nsh test --target linux Mark.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/` or made with `strobe render`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
