# MIDI files: read and tuning
<!-- dangle: depends=596,962 -->

Carries out "Music" of `docs/design/sound-and-tables.md`, without real instruments (350) and the page (360).

This is part 1 of the old plan 340. Waves and playback are 965. Do not write them here.

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md`, `docs/design/sound-and-tables.md` ("Music"), `crates/strobe-sound/src/` (300), `crates/strobe-core/src/yaml.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Read `.mid` files into a plain `Song`, and read/write the `.mid.yaml` file beside them that says how tracks sound.

## Files

- `crates/strobe-sound/Cargo.toml` — `midly` 0.5 (`default-features = false, features = ["alloc"]`, Unlicense, no dependencies)
- new `crates/strobe-sound/src/song.rs`
- `crates/strobe-core/src/project.rs`, `check.rs`
- new `crates/strobe-sound/tests/song.rs` (or extend existing tests)

## The file beside it

`music/theme.mid.yaml`:

```yaml
strobe: 1
volume: 0.9
tracks:
  - {track: 1, plays: square}
  - {track: 2, plays: triangle, volume: 0.7}
  - {track: 3, plays: noise, mute: true}
```

- `SongTuning` has `from_value` and `to_value`; `strobe-core` reads the YAML, as for `Tuning` (300).
- `track` counts from 1, only those that have notes. For a file with one track and several channels (format 0) it counts the channels that have notes, in order.
- `plays`: `square pulse triangle saw sine noise`, or the name of a real instrument (350), or a `.sf2` of the project (350). Until 350, a real name plays as the wave from the table below and is kept.
- `volume` 0 to 4 and `mute`. `name` may be given; it wins over the name in the file.
- `start`, `end`, `fadeIn`, `fadeOut`, `pitch` from 300 work as well: pitch in half steps, but here **without** changing the speed. `vary` is an error: "Music does not vary."
- Only what differs is written; the file goes when nothing is left. The `.mid` is never touched.

When nothing is said, by what the file asks for (General MIDI program, from 0):

| Programs | Wave |
|---|---|
| 0-23 keys and organs, 24-31 guitars | `pulse` |
| 32-39 basses | `triangle` |
| 40-55 strings and voices, 88-95 pads | `saw`, soft |
| 56-79 brass, reeds, pipes | `square` |
| 80-87 leads | `square` |
| the rest | `sine` |
| channel 10, drums | `noise` |

## song.rs

```rust
pub struct Song { pub tracks: Vec<Track>, pub tempo: Vec<(u32, u32)> /* tick, microseconds per quarter */, pub bars: Vec<(u32, u8, u8)>, pub per_quarter: u16, pub ticks: u32 }
pub struct Track { pub number: u16, pub name: String, pub channel: u8, pub program: u8, pub notes: Vec<Note>, pub controls: Vec<Control> }
pub struct Note { pub at: u32, pub long: u32, pub key: u8, pub strength: u8 }
pub enum Control { Volume(u32, u8), Pan(u32, u8), Bend(u32, i16), Pedal(u32, bool), Program(u32, u8) }
pub fn read(bytes: &[u8]) -> Result<Song, String>;
impl Song { pub fn seconds(&self, tick: u32) -> f64; pub fn tick(&self, seconds: f64) -> u32; }
```

- A note on with strength 0 is a note off. A note that never ends goes on to the end of its track. The same key struck again ends the first one. Time counted in frames (SMPTE) is supported through one fixed tempo.
- Broken files: read what can be read, and an error only when nothing is left: "theme.mid could not be read as MIDI."
- Limits, so a strange file cannot hang the editor: 200,000 notes, 1 hour.
- `Song` is plain data that can be compared. It is worked out from a file and never edited: people change song files (362), a `.mid` stays as it is. Say so in the file's first comment.

## In the project

- A `.mid` is allowed as `src` in a scene's `audio` and on a shot. If a check refuses other endings than sounds, add it.
- `strobe check` reports settings for tracks that do not exist.

## Tests

- Build small MIDI files in the test with `midly`'s writer: a tempo change in the middle (a note after it starts at the right second), format 0 with two channels, a note without an end, a struck again key, a broken second half.
- `SongTuning` round trip; only different values written; missing file deleted when empty; `.mid` bytes never change.
- `vary` in the tuning gives "Music does not vary."; `strobe check` reports unknown track numbers.

## Left out

Waves and playback (965), real instruments (350), song files written as text (341), the page (360), changing notes (362), echo, MIDI keyboards.

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound --test song`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
