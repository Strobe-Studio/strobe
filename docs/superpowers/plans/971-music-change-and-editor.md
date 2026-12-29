# strobe music change, locks and SongEditor
<!-- dangle: depends=342 -->

This is part 2 of the old plan 342. Look is 342; MIDI in/out is 972. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/settings.md` ("Adding a setting or a command"), `docs/design/command-line.md`, `crates/strobe-core/src/songs/mod.rs` (341/342/968), `crates/strobe-core/src/editor.rs` (scene `Editor` for undo/stamp/outside-change), `crates/strobe-cli/src/tools.rs`, `.agents/skills/verify/SKILL.md`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

**Plan 320/tuning.rs is not landed in this chain.** Implement `SongEditor` directly, following the scene `Editor` in `crates/strobe-core/src/editor.rs`. Do not wait for `tuning.rs`.

## Goal

An agent or the page can change one place in a song without touching another, with comments kept, locks respected and undo.

## Files

- new `crates/strobe-core/src/songs/change.rs`
- `crates/strobe-core/src/songs/mod.rs`
- `crates/strobe-cli/src/tools.rs`
- new `crates/strobe-core/tests/song_changes.rs`
- `crates/strobe-cli/tests/music.rs` — extend
- the template's skill `songs` — add "Change a song" section

## Change

`strobe music change theme '[…]'`, one or a list; all of them or none. `--try` says what would change and writes nothing.

| Command | Does |
|---|---|
| `{"do":"set_bars","pattern":"tune","bars":{"4":"A4 1/8, B4, C5, E5, A5 1/2"}}` | writes bars; `null` takes one out. For drums with `"drum":"kick"` |
| `{"do":"add_pattern","name":"tune-b","for":"lead","bars":4,"like":"tune"}` | `remove_pattern`, `rename` (also in parts, marks and locks) |
| `{"do":"shift","pattern":"tune","bars":"1-2","by":-12}`, `"by":"2 of the key"` | by half steps, or by steps of the scale: a voice a third above is `like` and `"2 of the key"` |
| `{"do":"strength","pattern":"tune","bars":"all","beats":[1],"to":"loud"}` | loud, plain, soft |
| `{"do":"stretch_bars","pattern":"tune","to":8}` | longer or shorter pattern |
| `{"do":"instrument","name":"lead","plays":"flute","volume":0.6}` | also adds one; `null` takes a field out |
| `{"do":"part","name":"fight","bars":8,"rows":["tune +12","beat"],"after":"calm"}` | also adds one; `remove_part`, `move_part` |
| `{"do":"top","tempo":120,"key":"C major"}` | |
| `{"do":"mark","at":"tune 3-4","say":"sadder"}`, `unmark`, `lock`, `unlock` | |

- A change goes through `yaml.rs`: only the lines of that bar change, comments stay. A range such as `1,3` of which one bar changes is split.
- **Locked is locked:** a command that would change the sound of a locked place is refused with its name, unless `"even_locked": true`. Changing an instrument's sound counts for all its patterns. What is compared are the notes that are heard, so writing a bar in another way is allowed.
- `SongFile::same(&self, other, at) -> bool` compares a place note for note (364 will use it).
- `SongEditor`: `open(path)`, `run(command)`, `undo`, `redo`, the file's stamp, and reports "changed outside" as scenes do.
- Add the commands to the tools list (067), so MCP has them too. Help has examples that run; mistakes say what to do next.

## The skill

Add the part "Change a song" to the template's `songs` skill: look first, change by command, look again, `strobe check`.

## Tests

- Every command, and back with undo to the same bytes.
- The ten changes of the trial as commands: bar anew, a third above, one bar longer, an octave down, loud on the first beat, twice the kicks, a rest more, a new part, half a beat later, a tone up in one part only.
- Refused at a lock; the same notes written differently pass; `even_locked` allows the change.
- A comment beside, above and inside a changed pattern stays.
- `SongEditor`: open, run, undo, redo, stamp; an outside change is reported.
- `--try` writes nothing; a list with one bad command writes nothing.
- Over MCP: `change` exists and works; the tool list matches its kept text.
- Help examples run.

## Left out

MIDI in and out (972), the page (360, 362), asking an agent for a song (364), sound files into notes.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test song_changes` and `cargo test -q -p strobe-cli --test music`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
