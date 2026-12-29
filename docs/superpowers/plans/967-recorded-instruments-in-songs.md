# Recorded instruments in songs, exports and the music command
<!-- dangle: depends=966 -->

This is part 3 of the old plan 350. Download/licence/names are 350; bank read/cut is 966. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md` ("Music"), `docs/design/command-line.md`, `docs/design/settings.md` ("Adding a setting or a command"), `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-sound/src/bank.rs`, `song.rs`, `waves.rs`, `take.rs`, `mix.rs`, `crates/strobe-core/src/project.rs`, `check.rs`, `crates/strobe-cli/src/tools.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

MIDI and song files play with recorded instruments when they are installed, exports carry only the instruments their songs use, and `strobe music` lists songs and their instrument cost.

## Files

- new `crates/strobe-sound/src/sampled.rs`
- `crates/strobe-sound/src/song.rs`, `waves.rs`, `take.rs`
- `crates/strobe-core/src/project.rs`, `check.rs` — custom `.sf2`/`.sf3` kind and location
- `crates/strobe-cli/src/tools.rs`, `src/main.rs`, new `crates/strobe-cli/src/music.rs` if needed
- new `crates/strobe-cli/tests/music.rs`
- `README.md` or file listing what Strobe uses

## sampled.rs

`rustysynth` 1.3 (MIT, only Rust, works in WebAssembly; with kira it adds about 56 KB compressed). It reads SF2 only, therefore the cut.

- For the tracks of a song that play real instruments: cut the bank to what they need (kept by the set of presets, so changing a note does not cut again), make one `Synthesizer` per song at 44,100 Hz with its reverb and chorus off, set each track's program on a channel of its own (16 at most per synthesizer; make a second one for more; drums on channel 10), and feed it events by sample time from `Song`, not from its own MIDI reader. So muting, volume and tempo come from one place.
- Its sound is added to that of 340's waves in the same `Take`. The end's 0.5 seconds become 2 for real instruments.
- Balance: one piano note at strength 100 is as loud as a square wave of the same strength, within 3 dB (compare the energy over 0.5 s). One constant.

```rust
/// What an export has to carry for these songs. None: only waves.
pub fn needed(songs: &[(Song, SongTuning)]) -> Result<Option<Vec<u8>>, String>
```

The player of a finished game reads that SF2 in place of the whole bank, through the same code.

## Rules

- Without `plays`, a track gets the instrument its program asks for, when the instruments are there.
- **Whoever has no instruments hears waves. A finished game must not depend on that:** exporting a song that needs them without having them is an error with "The recorded instruments are not installed. Run bin/instruments."
- **A SoundFont of one's own:** `"plays":"music/my-piano.sf2"`, `"program":0` (`bank` may be given too). `.sf2` and `.sf3` both work. `kind()` calls these `"other"`; `misplaced`: they belong in `music/`.

## Command

`strobe music [folder]` (also `strobe music list`, and with no word after it) lists each song, its tracks and what they play, and at the end "In a game: 4.4 MB for piano, flute". It is an entry `music` in `TOOLS` (067), so MCP has it too. `--instruments` lists the names that can be used, by group. Help has examples that run; mistakes say what to do next.

## Tests

- Tests that need real instruments skip with a printed line when not installed; the rest use the tiny SF2 from 966.
- A song with 20 tracks; a song where one track plays a wave and one an instrument.
- `needed` is `None` for waves only; for instruments it returns a cut bank with only kept presets; without instruments it returns the error message.
- A broken `.sf2` gives a message with the file's name.
- Custom `.sf2`/`.sf3` in a project: `kind()` is `"other"`; misplaced warning belongs in `music/`; `strobe check` reports it.
- `strobe music`/`music list` output, `--instruments` by group, MCP tool list; help examples run.
- With the real file installed: tracks with real instruments play non-silent sound mixed with waves.

## Left out

Packing instruments smaller in exports, echo and hall, SFZ, choosing single drums, plug-ins, page download UI (975), the song file format (341–342).

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound` and `cargo test -q -p strobe-cli --test music`, once with and once without `STROBE_INSTRUMENTS=/nowhere`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
