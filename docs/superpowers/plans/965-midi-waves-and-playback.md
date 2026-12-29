# MIDI waves and playback
<!-- dangle: depends=340 -->

This is part 2 of the old plan 340. Reading MIDI and tuning are 340. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md` ("Music"), `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-sound/src/song.rs`, `take.rs`, `mix.rs`, `voice.rs`, `crates/strobe-core/src/project.rs`, `check.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Turn a `Song` into a `Take` with waves made by our own code, so a `.mid` in `music/` plays wherever a sound does and costs a finished game nothing.

This is also the player for songs written as text (341): they become the same `Song`. Nothing here may assume that a song came from a MIDI file.

## Files

- new `crates/strobe-sound/src/waves.rs`
- `crates/strobe-sound/src/take.rs`, `mix.rs`, `voice.rs`, `song.rs`
- the template's `project-layout` skill
- `crates/strobe-sound/tests/waves.rs`

## waves.rs

```rust
/// The whole song as a Take, 44,100 Hz.
pub fn play(song: &Song, tuning: &SongTuning, from_tracks: Option<&[u16]>) -> Take
```

`song.rs` and `waves.rs` use no kira, so a browser can use them. Write the sounding as a struct that is asked for the next samples, with `play` asking until the end: 355 needs songs in pieces. It is worked out once and then a `Take` like any other, so trimming, repeating, scrubbing, videos and the timeline need nothing new. `Takes` keeps it by the stamps of both files and makes it on the background thread of 300 for long songs.

- Waves without a harsh edge: `square`, `pulse` (a quarter) and `saw` with PolyBLEP; `triangle` summed from the square; `sine` plain.
- Envelope: up in 5 ms, down to 70 % in 80 ms, held, off in 60 ms. The soft `saw`: up in 40 ms, off in 250 ms.
- Loudness: `(strength / 127)²` times the wave's own balance: sine 1, triangle 0.9, square 0.35, pulse 0.35, saw 0.4.
- Drums, by their key: 35, 36 a sine that falls from 150 to 45 Hz in 0.12 s; 38, 40 noise with a 180 Hz tone, 0.15 s; 42, 44 high noise, 0.05 s; 46 the same, 0.3 s; 49, 57 noise, 1 s; others noise of 0.1 s, higher for higher keys. Noise from a fixed seed, so it is the same each time.
- `Volume`, `Pan`, `Bend` (2 half steps) and `Pedal` are followed.
- The end has 0.5 s of room for the last notes to fade. **For repeating**, what sounds after the last bar is added at the start of the next time round; give `Take` a field `loops_at: Option<usize>` with the sample of the last bar's end, and let `Voice` use it when it repeats. (`again` in 341 will add a place that is not the start.)

## The guide for agents

In `project-layout`: `.mid` files are played directly; the file beside it says with what; list the six waves.

## Tests

- 440 Hz: count how often the wave of key 69 crosses zero in one second: 880 within 2.
- `mute`, `volume`, `pitch` 12 with the same length.
- Repeating: the second time round starts exactly at the end of the last bar, with the tail of the first under it.
- A 3 minute song with 5,000 notes: under 1 second in a release build. Print it.
- No sample above 1 before the soft bend for a chord of 6 notes at full strength.
- `strobe render` of a scene with a `.mid` has sound.
- A long song's first request is made on the background thread and does not block the caller.

## Left out

Real instruments (350), the page (360), song files written as text (341), changing notes (362), echo, MIDI keyboards.

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
