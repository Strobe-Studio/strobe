# Singer: music played piece by piece
<!-- dangle: depends=972,536 -->

Carries out the `singer.rs` part of "Music that follows the game" in `docs/design/music.md` and `docs/design/game-code.md`.

This is part 1 of the old plan 343. The game API and play scripts are 973. Do not write them here.

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/game-code.md`, the `singer.rs` section of `docs/superpowers/plans/later/355-midi-in-the-browser.md` (read its traps and tests; do not implement browser parts), `crates/strobe-sound/src/` (300, 536, 965, 967), `.agents/skills/verify/SKILL.md`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

A `Singer` plays a song piece by piece, can change part or level without a cut, and answers where it is. This is the core the game and window use; a `Take` of a whole song cannot change its way.

## Files

- new `crates/strobe-sound/src/singer.rs`
- `crates/strobe-sound/src/waves.rs`, `sampled.rs`, `voice.rs`
- new `crates/strobe-sound/tests/singer.rs`

## The Singer

The `singer.rs` section of plan 355 describes the traps (pieces must not be heard, `seek`, repeating) and tests. Carry it out as it stands there, with what is needed on top:

```rust
pub fn go(&mut self, section: usize, at: At, then: Option<usize>);
pub fn level(&mut self, track: usize, to: f32, over: f64);
pub fn place(&self) -> Place;      // section, bar, beat
```

- `waves::play` and the recorded instruments become "a `Singer` asked until it ends"; their tests stay as they are.
- In the window the speaker's `Voice` asks the singer on its own thread, at least 0.2 seconds ahead. `now` and `beat` throw away what was sung ahead with a fade of 10 ms.
- Scenes on a timeline, scrubbing and videos go on using `Take`.
- `At` places from the plan's game API: `"now"`, `"beat"`, `"bar"`, `"part"` (the game wraps them in 973).

## Tests

- 355's tests of the singer that need no browser.
- `go` at each of the four places: the first note of the new part lands on the expected sample; a long note goes on over the change; two `go` in one bar; `then`; another tempo.
- The place's `bar` over 10 minutes at 97 a minute: never more than one step off, no drift.
- `only` and `level` change without a jump over 0.02 between two samples.
- Singing 10 instruments needs under 10 % of one core in a release build. Print it.

## Left out

The JavaScript API, game host, `strobe play` determinism and scene swapping (973), browsers (355), sounds that fit themselves to the key, a page to try parts (976).

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
