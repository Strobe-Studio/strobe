# Real instruments for MIDI, and only the used ones in games
<!-- dangle: depends=340 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

MIDI plays with recorded instruments, and an export carries only those its songs use. It carries out the table in "Music" of `docs/design/sound-and-tables.md`.

Files: `crates/strobe-sound/Cargo.toml`, new `src/bank.rs`, new `src/sampled.rs`, `src/song.rs`; new `bin/instruments`; `crates/strobe-core/src/project.rs`; `crates/strobe-cli/src/tools.rs`, `src/main.rs`; `README.md` or the file that lists what Strobe uses.

## The instruments

**FluidR3 Mono GM** by Frank Wen, made mono by Michael Cowgill, version 2.315. MIT licence. 14,540,067 bytes as SF3 (its samples are packed as Ogg Vorbis).

- From: `https://raw.githubusercontent.com/beicause/soundfont/a117f6b4ec0ac9482ed3eff8e674e89557386625/FluidR3Mono_GM.sf3`
- sha256 `bac3363e097d182d2659db2e84a00f1c68d6c712181addc77c9f51da23a24897`

`bin/instruments` fetches it to `${XDG_DATA_HOME:-~/.local/share}/strobe/instruments/FluidR3Mono_GM.sf3` (on a Mac `~/Library/Application Support/Strobe/instruments/`), checks the hash, and leaves it when it is there and right. It is not in the repository. Packages for people will include it; that belongs to the release step.

It is found at `STROBE_INSTRUMENTS` (a file), else at that place, else beside the program in `instruments/`. When there is none, nothing fails: 340's waves play, and `pub fn instruments() -> Result<&'static Bank, String>` answers "The recorded instruments are not installed. Run bin/instruments." for the page (360) to show.

**The MIT notice has to travel** with the instruments and with anything cut from them. Put its text in `crates/strobe-sound/instruments-LICENSE.txt` (take the wording and the names from the licence file that belongs to the font; it is `https://raw.githubusercontent.com/musescore/MuseScore/v2.1.0/share/sound/FluidR3Mono_License.md` (for version 2.312; it also names Ethan Winer and Michael Schorsch and holds the README and COPYING; later versions of that file belong to another font), and do not write it from memory). `bank.rs` exports it as a constant, and says in a comment that every export with recorded instruments must add it to the game's notices.

## Names

`plays` takes a name for each of the 128 General MIDI instruments, short and in lower case with dashes: `piano bright-piano … bass-acoustic bass-finger bass-pick … violin … flute … drums`. Write the table in `bank.rs` once, with the program number, the label for people ("Finger bass") and the group ("Basses") for the menu. `drums` is bank 128, program 0; other kits are `drums-room`, `drums-power`, `drums-electronic`, `drums-jazz`, `drums-brush`, if the font has them: check by reading its list of presets, and drop what is not there.

Song files (341) use the same names in `plays`. Keep the table where both can read it.

Without `plays`, a track now gets the instrument its program asks for, when the instruments are there.

**Whoever has no instruments hears waves. A finished game must not depend on that:** exporting a song that needs them without having them is an error with the message above.

**A SoundFont of one's own:** `"plays":"music/my-piano.sf2","program":0` (`bank` may be given too). `.sf2` and `.sf3` both work. `kind()` calls these `"other"`; `misplaced`: they belong in `music/`.

## bank.rs: reading and cutting

```rust
pub struct Bank { /* the bytes, the tables */ }
impl Bank {
    pub fn read(bytes: Vec<u8>) -> Result<Bank, String>;
    pub fn presets(&self) -> Vec<(u16 /* bank */, u16 /* program */, String)>;
    /// A plain SF2 with only these, its samples unpacked to 16 bit.
    pub fn cut(&self, keep: &BTreeSet<(u16, u16)>) -> Result<Vec<u8>, String>;
}
```

The way through the tables: `phdr` to `pbag` to `pgen` (generator 41 is the instrument), `inst` to `ibag` to `igen` (generator 53 is the sample), `shdr`. Keep the global zones and the modulators, count everything anew, and write the closing records (`EOP`, `EOI`, `EOS`). Then:

- **Trap:** this file's `smpl` chunk has an odd length **without** the padding byte the format demands. Skip a byte after an odd chunk only when it is 0.
- In SF3 a sample has the flag `0x10`, its `start` and `end` are **bytes** in `smpl`, and its loop counts from the sample's own beginning. In SF2 all four count in samples of the whole. Unpack with kira's reader (Vorbis is on already), one channel, and put 46 zeros after each sample.
- After cutting, clear the flag.
- A cut bank with a linked stereo sample keeps both halves.

Measured on this file: flute 0.6 MB, strings 2.8 MB, piano 3.8 MB, drum kit 6.3 MB; piano, bass and kit together 11.4 MB, 9.0 MB packed.

## sampled.rs

`rustysynth` 1.3 (MIT, only Rust, works in WebAssembly; with kira it adds about 56 KB compressed). It reads SF2 only, therefore the cut.

- For the tracks of a song that play real instruments: cut the bank to what they need (kept by the set of presets, so changing a note does not cut again), make one `Synthesizer` per song at 44,100 Hz with its reverb and chorus off, set each track's program on a channel of its own (16 at most per synthesizer; make a second one for more; drums on channel 10), and feed it events by sample time from `Song`, not from its own MIDI reader. So muting, volume and tempo come from one place.
- Its sound is added to that of 340's waves in the same `Take`. The end's 0.5 seconds become 2 for real instruments.
- Balance: one piano note at strength 100 is as loud as a square wave of the same strength, within 3 dB (compare the energy over 0.5 s). One constant.

```rust
/// What an export has to carry for these songs. None: only waves.
pub fn needed(songs: &[(Song, SongTuning)]) -> Result<Option<Vec<u8>>, String>
```

The player of a finished game reads that SF2 in place of the whole bank, through the same code.

## Command

`strobe music [folder]` lists each song, its tracks and what they play, and at the end "In a game: 4.4 MB for piano, flute". It is an entry `music` in `TOOLS` (067), so MCP has it too. `--instruments` lists the names that can be used, by group.

## Tests

Tests that need the instruments are skipped with a printed line when they are not installed, and `bin/test` must pass both ways. Everything else uses a tiny SF2 that the test writes itself (one preset, one instrument, a sample of a sine with a loop).

- `cut`: only the kept preset is left; the tiny bank before and after sounds the same sample for sample.
- The odd chunk without padding; SF3 loops (with a tiny packed sample in `tests/data/`, under 10 KB).
- With the real file: each of the 128 and the kits can be cut and play a sound that is not silent; sizes as above within 5 %.
- A song with 20 tracks. A song where one track plays a wave and one an instrument.
- `needed` is `None` for waves only.
- A broken `.sf2` gives a message with the file's name.

## Left out

Packing instruments smaller in exports (step 7 decides), echo and hall, SFZ, choosing single drums, plug-ins.

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound`, once with and once without the instruments (`STROBE_INSTRUMENTS=/nowhere`).
- Every new test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
