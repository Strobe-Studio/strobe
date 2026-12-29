# strobe sound: change, SoundEditor and MCP
<!-- dangle: depends=303 -->

This is part 2 of the old plan 303. Look and make are 303; style docs/skills are 964. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md` ("Sounds made of layers"), `docs/design/command-line.md`, `docs/design/settings.md` ("Adding a setting or a command"), `crates/strobe-core/src/layered.rs`, `crates/strobe-core/src/editor.rs` (scene `Editor` for open/run/undo/redo/stamp/outside-change), `crates/strobe-cli/src/tools.rs`, `crates/strobe-cli/src/sound.rs` if 303 put helper code there. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

**Plan 320/tuning.rs is not landed in this chain.** Do not wait for `SongEditor` or `tuning.rs`. Implement `SoundEditor` directly, following the scene `Editor` in `crates/strobe-core/src/editor.rs`.

## Goal

An agent or the page (305) can change one layer without touching the others, with undo, comments kept and locks respected; `strobe sound new` starts a file from recordings.

## Files

- `crates/strobe-core/src/layered/change.rs` (or `crates/strobe-core/src/layered.rs` if not split)
- `crates/strobe-cli/src/tools.rs`
- new `crates/strobe-cli/src/sound.rs` if needed for the commands
- `crates/strobe-cli/tests/sound.rs` — extend
- `crates/strobe-core/tests/layered.rs` — extend for `SoundEditor`

## Change

`strobe sound change rifle '[…]'`, one or a list; all or none; `--try` writes nothing.

| Command | Does |
|---|---|
| `{"do":"set","layer":"body","pitch":-3,"below":7000}` | any field of 302; `null` takes one out; without `layer` for the whole sound |
| `{"do":"add","layer":"tail","plays":"audio/rifle/tail.wav","at":0.05}` | `remove`, `rename` |
| `{"do":"take","layer":"body","add":"audio/rifle/body-4.wav"}` | `"remove"` |
| `{"do":"lock","layer":"crack"}` | `unlock` |

- Changes go through `yaml.rs`: only those lines change, comments stay.
- A locked layer is refused by name unless `"even_locked": true`.
- `strobe sound new door --from audio/a.wav,audio/b.wav` makes a file with a layer for each.
- `SoundEditor` has `open(path)`, `run(command) -> state`, `undo`, `redo`, the file's stamp, and reports "changed outside" as scenes do.
- Add the commands to `crates/strobe-cli/src/tools.rs` (067) so MCP has them too. Help has examples that run; mistakes say what to do next.

## Tests

- Every command, and back with undo to the same bytes; `--try` writes nothing; a list with one bad command writes nothing.
- A lock refused by name; `even_locked` allows it; `unlock` works.
- Comments beside, above and inside a changed layer stay.
- `SoundEditor`: open, change, undo, redo, stamp; an outside change is reported.
- `strobe sound new` writes one layer per recording; the file passes `strobe check`.
- Over MCP: `change` and `new` exist; the list of tools matches its kept text.

## Left out

Style docs and skills (964), the page (305), asking AI (306), a map-chosen place, compressors.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test sound` and `cargo test -q -p strobe-core --test layered`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
