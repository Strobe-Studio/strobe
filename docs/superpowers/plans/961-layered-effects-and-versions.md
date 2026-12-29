# Layered sounds: punch, distance, place and versions
<!-- dangle: depends=302 -->

This is part 2 of the old plan 302. Layer rendering and filters are 302; project integration is 962. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md` ("Sounds made of layers"), `crates/strobe-sound/src/layers.rs`, `effects.rs`, `voice.rs`, `take.rs`, `mix.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Finish `make` with the whole-sound effects (punch, distance, place echo, the soft bend of 300), make six versions when a sound varies, and keep them in `Takes` so they are made once and stay fresh.

## Files

- `crates/strobe-sound/src/effects.rs` — punch, distance, place
- `crates/strobe-sound/src/layers.rs`, `take.rs`, `lib.rs`
- `crates/strobe-sound/tests/layers.rs`, `tests/effects.rs`

## Whole-sound effects

These numbers were tried in Rust before this was written. Use them; do not stop to tune by ear.

- **`punch`:** two followers of the loudness, one quick (0.5 ms up), one slow (20 ms up), both 20 ms down. Gain `1 + 2 * punch * max(0, (quick - slow) / quick)`. At 1 the peak was 2.9 times as high, and the tail 2 dB louder.
- **`distance` d:** direct sound `1 / (1 + d/10)`, echo the square root of that, `below` at `18000 / (1 + d/60)`.
- **`place`:** eight delay lines in a ring (Householder), each with one low pass, lengths `size` times 1, 1.127, 1.271, 1.409, 1.553, 1.733, 1.873, 2.017, made odd. Each line loses `10^(-3 * length / (rate * decay))` a round. The input is made dark once at `bright`; in the ring the low pass lies at four times that. Even lines go left, odd ones right.

| Place | Size ms | Decay s | Bright Hz | Begins after ms | Amount |
|---|---|---|---|---|---|
| room | 13 | 0.35 | 7000 | 3 | 0.25 |
| hall | 47 | 1.8 | 5000 | 18 | 0.35 |
| street | 61 | 1.2 | 3500 | 35 | 0.35 |
| forest | 73 | 0.9 | 1800 | 45 | 0.20 |
| field | 97 | 1.4 | 1200 | 120 | 0.10 |

- The measured decay was within 0.1 s of what was asked. A shot of 0.4 s took 2 to 7 ms to make.
- Apply the soft bend of 300 last, after punch, distance and place, as in 300.

## Versions and Takes

- When something varies (`vary`, or several takes) **six versions** are made, else one.
- Each time the sound plays another one is taken, never the same twice running. A video chooses by the seed of 300, so two renders are equal.
- `Takes` keeps them under the stamps of the file and of all its recordings, and makes them in the background.

## Tests

- Filters are already covered in 302's tests.
- The decay of each place is within 10% of the table.
- No value is ever not a number, also for silence and for a single loud sample.
- Six versions differ; the same version is never taken twice running; two renders with the same seed are equal; the game's own random numbers are untouched (536).
- A changed recording and a changed number are both heard at the next play (by the file stamps).
- 20 layered sounds of 1 second, all versions: print the time and the memory.
- Nobody listened: say so, and leave `/tmp/strobe-layers.wav` with one example at each place for the person.

## Left out

Project integration/check (962), commands (303), page (305), asking AI (306), compressors, sounds in browsers (450).

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound --test layers` and `--test effects`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
