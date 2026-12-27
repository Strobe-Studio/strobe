# MIDI files play, with simple waves
<!-- dangle: depends=591,302 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A `.mid` in `music/` plays wherever a sound does, with waves made by our own code, so it costs a finished game nothing. It carries out "Music" in `docs/design/sound-and-tables.md`, without the real instruments (350) and the page (360).

This is also the player for songs written as text (341, `docs/design/music.md`): they become the same `Song`. Nothing here may assume that a song came from a MIDI file. It really needs only 300; 591 is there for the order.

Files: `crates/strobe-sound/Cargo.toml`, new `src/song.rs`, new `src/waves.rs`, `src/take.rs`, `src/mix.rs`; `crates/strobe-core/src/project.rs`, `check.rs`; the template's `project-layout` skill.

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

- `SongTuning` has `from_value` and `to_value`, and `strobe-core` reads the YAML, as for `Tuning` (300).
- `track` counts from 1, only those that have notes. For a file with one track and several channels (format 0) it counts the channels that have notes, in order.
- `plays`: `square pulse triangle saw sine noise`, or the name of a real instrument (350), or a `.sf2` of the project (350). Until 350, a real name plays as the wave from the table below and is kept.
- `volume` 0 to 4 and `mute`. `name` may be given; it wins over the name in the file.
- `start`, `end`, `fadeIn`, `fadeOut`, `pitch` from 300 work as well: pitch in half steps, but here **without** changing the speed. `vary` is an error: "Music does not vary."
- Only what differs is written, the file goes when nothing is left. The `.mid` is never touched.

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

`midly` 0.5 (Unlicense, no dependencies with `default-features = false, features = ["alloc"]`).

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

## waves.rs

```rust
/// The whole song as a Take, 44,100 Hz.
pub fn play(song: &Song, tuning: &SongTuning, from_tracks: Option<&[u16]>) -> Take
```

`song.rs` and `waves.rs` use no kira, so a browser can use them. Write the sounding as a struct that is asked for the next samples, with `play` asking until the end: 355 needs songs in pieces. It is worked out once and then a `Take` like any other, so trimming, repeating, scrubbing, videos and the timeline need nothing new. `Takes` keeps it by the stamps of both files.

- Waves without a harsh edge: `square`, `pulse` (a quarter) and `saw` with PolyBLEP; `triangle` summed from the square; `sine` plain.
- Envelope: up in 5 ms, down to 70 % in 80 ms, held, off in 60 ms. The soft `saw`: up in 40 ms, off in 250 ms.
- Loudness: `(strength / 127)²` times the wave's own balance: sine 1, triangle 0.9, square 0.35, pulse 0.35, saw 0.4.
- Drums, by their key: 35, 36 a sine that falls from 150 to 45 Hz in 0.12 s; 38, 40 noise with a 180 Hz tone, 0.15 s; 42, 44 high noise, 0.05 s; 46 the same, 0.3 s; 49, 57 noise, 1 s; others noise of 0.1 s, higher for higher keys. Noise from a fixed seed, so it is the same each time.
- `Volume`, `Pan`, `Bend` (2 half steps) and `Pedal` are followed.
- The end has 0.5 s of room for the last notes to fade. **For repeating**, what sounds after the last bar is added at the start of the next time round; give `Take` a field `loops_at: Option<usize>` with the sample of the last bar's end, and let `Voice` use it when it repeats.

## In the project

- A `.mid` is allowed as `src` in a scene's `audio` and on a shot. If a check refuses other endings than sounds, add it.
- `strobe check` reports settings for tracks that do not exist.
- The first request of a long song works on the background thread of 300.

## Tests

- Build small MIDI files in the test with `midly`'s writer: a tempo change in the middle (a note after it starts at the right second), format 0 with two channels, a note without an end, a struck again key, a broken second half.
- 440 Hz: count how often the wave of key 69 crosses zero in one second: 880 within 2.
- `mute`, `volume`, `pitch` 12 with the same length.
- Repeating: the second time round starts exactly at the end of the last bar, with the tail of the first under it.
- A 3 minute song with 5,000 notes: under 1 second in a release build. Print it.
- No sample above 1 before the soft bend for a chord of 6 notes at full strength.
- `strobe render` of a scene with a `.mid` has sound.

## The guide for agents

In `project-layout`: `.mid` files are played directly; the file beside it says with what; the six waves.

## Left out

Real instruments (350), the page (360), song files (341), changing notes (362), echo, MIDI keyboards.

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound`.
- Every new test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
