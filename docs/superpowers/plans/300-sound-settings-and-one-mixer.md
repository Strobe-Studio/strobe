# Sound settings, and one mixer for playing and rendering
<!-- dangle: depends=210,062 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A sound can have trim, fades, volume, pitch and small variation, kept beside the file. The speaker, a rendered video and later the native player use the same mixing code, and the browser player the same rules. It carries out "The original is never changed" in `docs/design/sound-and-tables.md`.

Files: `crates/strobe-sound/src/lib.rs`, new `take.rs`, `voice.rs`, `mix.rs`, `Cargo.toml`; `crates/strobe-core/src/project.rs`, `check.rs`; `crates/strobe-cli/src/render.rs`; `ext/strobe-native/src/lib.rs`; the template's `project-layout` skill.

## The settings file

`audio/bounce.wav.yaml`, beside `audio/bounce.wav`:

```yaml
strobe: 1
start: 0.02
end: 0.58
fadeIn: 0
fadeOut: 0.12
volume: 0.8
pitch: -2
vary: 0.05
```

| Field | Left out | Range |
|---|---|---|
| `start`, `end`: seconds of the file | 0, its end | `start` under `end` |
| `fadeIn`, `fadeOut`: seconds, as heard | 0 | together at most the length |
| `volume` | 1 | 0 to 4 |
| `pitch` in half steps; also changes the length, as a tape does | 0 | -24 to 24 |
| `vary` | 0 | 0 to 0.5 |

Only what differs is written. A file with nothing left in it but `strobe` is removed. Unknown fields are an error. All of this is `pub struct Tuning` in `voice.rs`, with `from_value`, `to_value` (`serde_json::Value`) and `is_plain`. `strobe-sound` knows no YAML: `strobe-core` reads and writes the file with `yaml.rs` (062; `docs/design/settings.md`, "YAML files that are part of the work").

**vary:** each time it plays, the speed is multiplied by a number from `1 - vary` to `1 + vary` and the volume by another from `1 - vary` to 1. The numbers come from a small generator of our own (xorshift), seeded by the file's path, the place in the scene's `audio` and the frame it starts on. So two renders are equal. The sound page and game code give a new seed each time.

## Three parts

```rust
// take.rs: a decoded file, shared. 16 bits, 2 channels, its own rate.
pub struct Take { pub rate: u32, pub frames: Vec<[i16; 2]> }
pub fn read(bytes: Vec<u8>) -> Result<Take, String>;            // through kira's StaticSoundData
pub struct Takes { /* path and stamp to Arc<Take>; at most 400 MB, the oldest go first */ }

// voice.rs: one sound that plays. The only place that knows trim, fades, volume, pitch, repeats.
pub struct Voice { pub take: Arc<Take>, pub tuning: Tuning, pub volume: f32, pub speed: f64, … }
impl Voice { pub fn seek(&mut self, seconds: f64); pub fn add(&mut self, out: &mut [[f32; 2]], rate: u32); pub fn done(&self) -> bool }

// mix.rs: a scene's sounds, worked out from its frames.
pub struct Mix { … }
impl Mix {
    pub fn new(scene: &Scene, frame: u32, load: &mut dyn FnMut(&str) -> Result<(Arc<Take>, Tuning), String>) -> (Mix, Vec<String> /* what is wrong */);
    pub fn fill(&mut self, out: &mut [[f32; 2]], rate: u32);
    pub fn done(&self) -> bool;
}
```

- `Voice::add` reads between samples with a cubic through 4 points. At speed 1 and the same rate the samples come out unchanged.
- Fades are straight in loudness as people hear it: `gain = t * t`.
- Starting in the middle (scrubbing) gives the right gain inside a fade.
- `take.rs` alone may use kira to read files. `voice.rs` and `mix.rs` must not, and a function `cues(scene, frame) -> Vec<Cue>` gives the finished numbers (start, place in the file, speed, gain, fades, end) without any samples. In a browser the browser itself reads and plays the files (450), from those numbers.
- After the sum: values above 1 are bent softly, `x / (1 + |x|^8)^(1/8)`, so a loud place does not crackle.
- `skip` in a scene's `audio` is added to `start`, as heard. Old scenes sound the same: same start within 1 sample at the same rate, same loudness within 0.1 dB (the soft bend touches loud ones only).

**The speaker** becomes one kira sound that owns a `Mix` (implement `kira::sound::Sound` and `SoundData`; its `process` calls `fill`). kira stays for the outputs and the change of rate. The streaming sounds go. Everything works from decoded files, so scrubbing, repeating and rendering are exact.

`Takes` is filled in the background: when a scene opens, `strobe-native` reads its sounds on a thread. When Play is pressed before one is ready, the others play, and it comes in at the right place once it is ready. A 4 minute song takes about 45 MB and well under a second in a release build; print the measured time in a test. Dev builds: kira and its readers are optimised already in `ext/strobe-native/Cargo.toml`; do the same in the workspace for `symphonia*` packages if `cargo test` gets slow.

**Rendering:** `render.rs` makes a WAV of 48,000 Hz, 16 bit, 2 channels in the temporary folder by calling `fill` until the last frame, and gives it to ffmpeg as one input. All `adelay`, `amix` and `volume` filters go. The WAV writer is 20 lines of our own in `take.rs`; recording (330) uses it too.

## In the project

- `Project::tuning(path) -> Result<Tuning, String>` reads the file beside a sound; a missing one is plain.
- `files()` (the list for the window) leaves out `X.json` when `X` is a sound or a `.mid` in the same folder. `strobe check` still sees it, and says when one is broken or its sound is gone.
- `Project::beside(path) -> Option<String>` gives the settings file of a sound. Renaming and deleting in the Library (100) use it when they are there.
- The speaker looks at stamps, so an agent's change to the settings is heard at the next Play.

## Tests

- `Tuning`: round trip, ranges, empty is removed.
- `Voice` with a rising row of samples: trim gives the right first and last; a fade is 0 at its end and 0.25 of full in its middle; `pitch` 12 is half as long; `seek` into the middle gives the same samples as playing up to there (all at speed 1 and at 1.3).
- `vary`: within its range, the same seed gives the same, other seeds other ones.
- `Mix`: two sounds overlap; one that starts at frame 13 of 24 a second begins at sample 24,000 at 48,000 Hz; filling in pieces of 1, 64 and 1,000 gives the same as in one.
- Old behaviour: the test `starts_where_the_picture_is…` still holds in the new form, with the missing file named.
- `strobe render` of the example: the sound is as long as the picture, silent before frame 13 and not after.
- `cargo build --target wasm32-unknown-unknown -p strobe-sound --no-default-features` if the target is there: put `cpal` behind a feature that is on by default.

## The guide for agents

In `project-layout`: what the file beside a sound is, with the example, and: "Never change or convert the original to make it quieter or shorter. Write this file."

## Left out

New fields in scenes (310), the sound page (320), effects, changing pitch without the length, more than 2 channels.

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound` and `cargo test -q -p strobe-cli`.
- Every new test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
