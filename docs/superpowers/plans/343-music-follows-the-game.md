# Music that follows the game
<!-- dangle: depends=342,536 -->

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/game-code.md`, the code of 536 (`crates/strobe-game/js/strobe.js`, `host.rs`, `ext/strobe-native/src/game.rs`) and of 300 (`voice.rs`, `mix.rs`), `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A game goes from `calm` to `fight` on the next bar, and brings instruments in and out, without a cut in the music.

Files: new `crates/strobe-sound/src/singer.rs`, `waves.rs`, `sampled.rs`, `voice.rs`; `crates/strobe-game/js/strobe.js`, `src/host.rs`, new `tests/music.rs`; `ext/strobe-native/src/game.rs`; `crates/strobe-code/src/play.rs` (and `types/strobe.d.ts` if 530 made it); the template's skills `game-code` and `songs`.

## In code

```ts
const music = sounds.music("theme");         // as in 536; now it gives back the song that plays
music.go("fight");                           // when the bar ends
music.go("fight", { at: "beat" });           // "now", "beat", "bar", "part"
music.go("won", { then: "calm" });           // once, then on with calm
music.only("lead", "bass");                  // the others fade out within a beat
music.all();
music.level("kit", 0.4, { over: 2 });        // seconds
music.part; music.bar; music.beat;           // where it is
music.on("bar", (n) => this.flash());        // also "beat", "part"
```

- Unknown part or instrument: an error with the nearest name. A recording or a `.mid` knows `level` of the whole only; the others say what they need: "theme.ogg is a recording. Parts need a song file."
- The last `go` before the place counts. Notes that sound go on to their end over the change; new ones come from the new part. Different `tempo`: from the change on.
- `bar` and `beat` come from the game's own steps, worked out from the song's times, **not from the speaker**: the same game says them in the same step on every computer, also without sound and in `strobe play` (565). `go` takes effect in both by the same reckoning. Test this first; it decides how the rest is built.
- A paused game pauses its music. Another scene keeps the music unless it asks for another.

## Sung piece by piece

A `Take` of a whole song cannot change its way. So the `Singer` that 355 describes for web games is built **here**, in `singer.rs`, with what is needed on top: 355's section "singer.rs" has its traps (pieces must not be heard, `seek`, repeating) and tests; carry it out as it stands there, and add:

```rust
pub fn go(&mut self, section: usize, at: At, then: Option<usize>);
pub fn level(&mut self, track: usize, to: f32, over: f64);
pub fn place(&self) -> Place;      // section, bar, beat
```

`waves::play` and the recorded instruments become "a `Singer` asked until it ends"; their tests stay as they are. In the window the speaker's `Voice` asks the singer on its own thread, at least 0.2 seconds ahead; `now` and `beat` throw away what was sung ahead with a fade of 10 ms. Scenes on a timeline, scrubbing and videos go on using `Take`.

## Tests

- 355's tests of the singer that need no browser.
- `go` at each of the four places: the first note of the new part to the sample; a long note goes on over the change; two `go` in one bar; `then`; another tempo.
- The steps of `bar` over 10 minutes at 97 a minute: never more than one step off, no drift.
- Two runs of `strobe play` with the same seed give the same list of parts, bars and steps, with sound on and off.
- `only` and `level` without a jump over 0.02 between two samples.
- Singing 10 instruments needs under 10 % of one core in a release build. Print it.

## Left out

Browsers (355), sounds that fit themselves to the key, a page to try the parts (362 has Play for each part).

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound` and `cargo test -q -p strobe-game --features quick --test music`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
