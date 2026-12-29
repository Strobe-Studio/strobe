# SoundFont bank: read and cut
<!-- dangle: depends=350 -->

This is part 2 of the old plan 350. Download, licence and names are 350; synthesis/exports/command are 967. Do not rewrite them here.

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md` ("Music"), `.agents/skills/verify/SKILL.md`, `crates/strobe-sound/src/bank.rs`, `crates/strobe-sound/Cargo.toml`, `crates/strobe-sound/src/voice.rs`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Read an `.sf2` or `.sf3` bank, list its presets, and cut it down to only the presets a song needs, with the samples unpacked and valid.

## Files

- `crates/strobe-sound/src/bank.rs`
- `crates/strobe-sound/Cargo.toml` (dependencies needed to read/unpack, e.g. kira's Vorbis reader already used by the workspace)
- new `crates/strobe-sound/tests/bank.rs`
- tiny SF3 fixture under `crates/strobe-sound/tests/data/` (under 10 KB)

## bank.rs

```rust
pub struct Bank { /* the bytes, the tables */ }
impl Bank {
    pub fn read(bytes: Vec<u8>) -> Result<Bank, String>;
    pub fn presets(&self) -> Vec<(u16 /* bank */, u16 /* program */, String)>;
    /// A plain SF2 with only these, its samples unpacked to 16 bit.
    pub fn cut(&self, keep: &BTreeSet<(u16, u16)>) -> Result<Vec<u8>, String>;
}
pub fn instruments() -> Result<&'static Bank, String>;   // cached read of instruments_file() from 350
```

When the file is missing, `instruments()` returns "The recorded instruments are not installed. Run bin/instruments."; nothing else fails.

The way through the tables: `phdr` to `pbag` to `pgen` (generator 41 is the instrument), `inst` to `ibag` to `igen` (generator 53 is the sample), `shdr`. Keep the global zones and the modulators, count everything anew, and write the closing records (`EOP`, `EOI`, `EOS`). Then:

- **Trap:** this file's `smpl` chunk has an odd length **without** the padding byte the format demands. Skip a byte after an odd chunk only when it is 0.
- In SF3 a sample has the flag `0x10`, its `start` and `end` are **bytes** in `smpl`, and its loop counts from the sample's own beginning. In SF2 all four count in samples of the whole. Unpack with kira's reader (Vorbis is on already), one channel, and put 46 zeros after each sample.
- After cutting, clear the flag.
- A cut bank with a linked stereo sample keeps both halves.
- Check the font's preset list and drop any drum kits named in 350 that the font does not have (the real file has them; the tiny test bank does not).

Measured on this file: flute 0.6 MB, strings 2.8 MB, piano 3.8 MB, drum kit 6.3 MB; piano, bass and kit together 11.4 MB, 9.0 MB packed.

## Tests

- Everything not needing the real instruments uses a tiny SF2 written by the test (one preset, one instrument, a sample of a sine with a loop).
- `cut`: only the kept preset is left; the tiny bank before and after sounds the same sample for sample.
- The odd chunk without padding is read; SF3 loops work with the tiny packed sample in `tests/data/`.
- With the real file installed: each of the 128 and the kits can be cut and play a sound that is not silent; sizes as above within 5%.
- `instruments()` gives the exact message when `STROBE_INSTRUMENTS=/nowhere`.
- A broken `.sf2` gives a message with the file's name; reading never panics on cut/lying buffers.
- Tests needing the real instruments are skipped with a printed line when they are not installed; `bin/test` must pass both ways.

## Left out

Synthesis, mixing into songs, exports and the music command (967), packing instruments smaller, echo/hall, SFZ, choosing single drums, plug-ins, page download UI (975).

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound --test bank`, once with and once without `STROBE_INSTRUMENTS=/nowhere`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
