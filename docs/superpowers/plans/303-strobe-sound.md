# strobe sound: look at and change layered sounds, and a sound style
<!-- dangle: depends=302,068 -->

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md` ("Sounds made of layers"), `crates/strobe-core/src/layered.rs` (302), `crates/strobe-cli/src/tools.rs` (067), the template's `AGENTS.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

An agent that cannot hear finds out what a sound is like and changes one layer without touching the others, in the shell and over MCP. Every new project says how it should sound.

Files: `crates/strobe-core/src/layered.rs`, new `src/layered/look.rs`, `change.rs`; `crates/strobe-cli/src/tools.rs`; `crates/strobe-core/src/project.rs` (`STARTERS`); the template's `AGENTS.md`, new `docs/sound-style.md`, new skill `sounds`, skill `documents`, with the copies in the example; new `crates/strobe-cli/tests/sound.rs`.

## Look

`strobe sound look rifle`, also `--json`:

```
rifle: 0.98 seconds, 5 layers, 6 versions, loudest -3 dB, in a street, 12 m away
crack  0.00-0.13  -9 dB   low 2 %  middle 31 %  high 67 %   locked
body   0.01-0.43  -5 dB   low 38 % middle 49 %  high 13 %   3 takes
thump  0.00-0.25  -7 dB   low 99 %                           sine 120 to 45
Look at: bolt is 24 dB quieter than body and may not be heard.
```

Loudness is the loudest 50 ms. Low is under 200 Hz, high over 2,000. Hints are worked out, never guessed, each with a test: a layer over 20 dB under the loudest; the bend at work for more than 10 ms; over 0.05 s of silence before the first sound; two layers whose first peaks lie 5 to 30 ms apart (heard as a double hit); a single take in a sound that code plays. `--picture out.png` draws the layers under each other.

`strobe sound make rifle --to out.wav --times 10 --every 0.4` writes what ten in a row sound like.

## Change

`strobe sound change rifle '[…]'`, one or a list; all or none; `--try` writes nothing.

| Command | Does |
|---|---|
| `{"do":"set","layer":"body","pitch":-3,"below":7000}` | any field of 302; `null` takes one out; without `layer` for the whole sound |
| `{"do":"add","layer":"tail","plays":"audio/rifle/tail.wav","at":0.05}` | `remove`, `rename` |
| `{"do":"take","layer":"body","add":"audio/rifle/body-4.wav"}` | `"remove"` |
| `{"do":"lock","layer":"crack"}` | `unlock` |

Through `yaml.rs`: only those lines, comments stay. A locked layer is refused by name unless `"even_locked": true`. `strobe sound new door --from audio/a.wav,audio/b.wav` makes a file with a layer for each. `SoundEditor` with undo and the stamp, as `SongEditor` (342) or `tuning.rs` if one is there: the page (305) uses it.

## The sound style

- `docs/sound-style.md` is a starter beside `art-style.md`, at most 40 lines, with headings to fill in: real or 8-bit; music by place (mood, speed, instruments); effects; how loud, compared with the loudest; what to avoid; approved examples. It starts with "Say here how it should sound and what to leave out." A project made before does not get one by itself.
- `AGENTS.md` of the template: "Before anything that is seen, read `docs/art-style.md`. Before anything that is heard, read `docs/sound-style.md`, if it is there."
- **The skill `sounds`,** at most 80 lines: read the style; when one recording with a file beside it is enough (300) and when layers are better; what the layers of a shot, a step, a door and an explosion are; words into numbers ("heavier": lower `pitch` of the body, a longer `thump`, not only louder; "further away": `distance`; "sharper": `punch`, `above` of the crack); look before and after; never write over a recording; the person decides by ear, so say which file to listen to.

## Tests

- Every command and back with undo to the same bytes; a lock; comments; `look` against kept text; each hint with a sound that has it and one that has not.
- Over MCP: `look` and `change`. The list of tools against its kept text.
- Every example of the skill is read. A new project has `docs/sound-style.md`, and `strobe check` prints nothing.

## Left out

The page (305), asking AI for a layer (306), checking a project against its sound style.

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test sound`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
