# Music follows the game
<!-- dangle: depends=343 -->

This is part 2 of the old plan 343. The `Singer` core is 343. Do not rewrite it here.

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/game-code.md`, the code of 536 (`crates/strobe-game/js/strobe.js`, `src/host.rs`), `crates/strobe-sound/src/voice.rs`, `mix.rs`, `singer.rs` (343), `ext/strobe-native/src/game.rs`, `crates/strobe-code/src/play.rs` if present, `.agents/skills/verify/SKILL.md`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

**Plan 530 is not landed in this chain.** If `types/strobe.d.ts` does not exist, skip that file.

## Goal

A game goes from `calm` to `fight` on the next bar, and brings instruments in and out, without a cut in the music — in the Play tab and by script.

## Files

- `crates/strobe-game/js/strobe.js`
- `crates/strobe-game/src/host.rs`
- new `crates/strobe-game/tests/music.rs`
- `ext/strobe-native/src/game.rs`
- `crates/strobe-code/src/play.rs` (and `types/strobe.d.ts` if 530 made it)
- the template's skills `game-code` and `songs`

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
- `bar` and `beat` come from the game's own steps, worked out from the song's times, **not from the speaker**: the same game says them in the same step on every computer, also without sound and in `strobe play` (565). `go` takes effect in both by the same reckoning. Build them this way; do not base them on the speaker.
- A paused game pauses its music. Another scene keeps the music unless it asks for another.

## Tests

- Building a small song with `calm` and `fight`: `go` at each of `"now"`, `"beat"`, `"bar"`, `"part"` takes effect on the right sample; a long note continues over the change; two `go` in one bar last wins; `then` plays once then returns; another tempo takes effect from the change.
- Two runs of `strobe play` with the same seed give the same list of parts, bars and steps, with sound on and off.
- `only` and `level` do not jump over 0.02 between two samples.
- Unknown part/instrument errors include the nearest name; recording/`.mid` messages as above.
- Paused game pauses music; another scene keeps music unless it calls `sounds.music` for another.
- `music.on("bar"/"beat"/"part", …)` fires at the matching game steps.
- `crates/strobe-game/tests/music.rs` passes with `--features quick`; the template skills `game-code` and `songs` mention the API.

## Left out

Browsers (355), sounds that fit themselves to the key, a page to try parts (976), audio mixing changes.

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound` and `cargo test -q -p strobe-game --features quick --test music`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
