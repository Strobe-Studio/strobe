# Record a sound
<!-- dangle: depends=320 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/nsh-window/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

People record a voice, a noise or a hummed tune straight into the project. It carries out **Record** in "The sound view" of `docs/design/sound-and-tables.md`.

Files: new crate `crates/strobe-record` (`Cargo.toml`, `src/lib.rs`); `ext/strobe-native/Cargo.toml`, `src/lib.rs`; `src/studio.ts`, `src/sound.tsx`, `src/commands.ts`, `src/files.tsx`; new `Record.test.tsx`.

## The crate

`strobe-record`, AGPL-3.0, for the editor only: a finished game must not carry code that listens. It depends on `cpal` 0.18 (Apache-2.0, already used by `strobe-sound`, with the `pulseaudio` feature on Linux as there) and on `strobe-sound` for writing WAV (300).

```rust
pub struct Recorder { /* the stream, a shared buffer */ }
/// The microphones by name, the usual one first.
pub fn inputs() -> Vec<String>;
impl Recorder {
    pub fn start(input: Option<&str>) -> Result<Recorder, String>;
    pub fn level(&self) -> f32;               // the loudest since it was last asked, 0 to 1
    pub fn seconds(&self) -> f64;
    pub fn wave(&self, columns: usize) -> Vec<[f32; 2]>;   // what there is so far
    pub fn stop(self) -> Result<Take, String>;
}
```

- Take the input's own configuration (`default_input_config`), whatever its kind of numbers: handle `I8`, `I16`, `I32`, `F32`, others give "This microphone sends sound in a form Strobe cannot read." cpal's own example `record_wav.rs` shows the shape; write ours ourselves.
- One channel is written to both sides. More than 2: the first two.
- The callback must never wait: put samples in a ring made before the start (`std::sync::mpsc` with ready blocks is enough), and collect them on a thread of our own.
- Never longer than 10 minutes; then it stops by itself and keeps what it has.
- Errors in people's words: no microphone: "No microphone was found."; not allowed: "The system does not let Strobe use the microphone." On a Mac an app also needs the text `NSMicrophoneUsageDescription` in its `Info.plist`: look in `nsh.toml` or wherever the app's packaging is described, and add "To record sounds into your project."
- When the microphone is pulled out during recording, what was recorded is kept, and the message says so.

**After stopping:** quiet at both ends (below -50 dB) is not cut from the file; instead the settings beside it (300) get `start` and `end`, with 0.05 seconds left around the sound. So nothing is lost. If everything is that quiet, the file is kept, no settings are written, and the page says "Nothing was heard. Is the right microphone chosen?"

## Where it goes

A new file `audio/recording-1.wav`, the next free number, 48,000 Hz or the input's own rate, 16 bit. Nothing is written before Stop. On the page of an existing sound, Record also makes a **new** file and opens it, and never records over the old one. To use it in place of the old one there is Replace.

**For a layer** (305): when the page of a layered sound is open, Record stands under "Add a layer". The recording goes to `audio/<sound>/` and becomes a layer.

## The window

- On the sound page at the right of the top row, as in the mockup: a red dot and **Record**.
- Also "Record a sound" in the File menu and in the Files list's "New" menu.
- While recording, the page shows the recording: the wave grows from the left in red `#ef4444`, the time counts, and in place of Play stands a round red Stop button. Before the first sound comes: "Listening…" If the level stays at exactly 0 for 2 seconds: "Nothing comes from this microphone." with the menu of microphones under it.
- Space or Enter stops and keeps. Escape stops and throws away, without a question when it was under 3 seconds, otherwise "Throw away 12 seconds?" in place, with Keep and Throw away.
- The microphone's name stands in grey under the wave and is a menu. The choice is kept in `Storage`, not in the project.
- Changing the tab stops and keeps.
- After stopping, the new sound's page is open with its name chosen for typing, so it can be called something at once. That is a rename of the file (with its settings, 300).
- While it records, no other sound plays.

## Asking

Nothing listens until Record is pressed, and the stream is closed at Stop, so the system's own sign for a microphone in use goes away.

## Tests

- Put the thread and the ring behind a trait so that a test can feed made up samples: one channel, two, six; three kinds of numbers; an end in the middle.
- The settings after a sound with silence on both sides; all silence.
- Free names: `recording-1` exists, the next is `-2`.
- `STROBE_RECORD_FROM=<a wav file>` makes `strobe-native` use that file as a microphone, at real speed. The window test uses it, since a test machine has none.
- Window (`Record.test.tsx`): Record, picture after half a second, Space, the page of the new file, picture; Record and Escape: no file. With no microphone at all the message shows and the app goes on.
- A test marked `#[ignore]` that records 1 second from the real microphone and prints its level, run only by hand.

## Left out

Humming to notes, recording while a scene plays, several microphones, taking out noise.

## When you are done

- Quick check while working: `cargo test -q -p strobe-record` and `bin/hidden nsh test --target linux Record.test.tsx`.
- Every new test above exists and passes, and you have looked at the pictures the tests leave in `.nsh/shots/`.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
