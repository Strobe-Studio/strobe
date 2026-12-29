# Recorded instruments: download, licence and names
<!-- dangle: depends=965 -->

Carries out the instrument asset, licence and name table of "Music" in `docs/design/sound-and-tables.md`.

This is part 1 of the old plan 350. Reading/cutting the bank is 966; using it in songs/exports/commands is 967. Do not write them here.

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md` ("Music"), `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md`, `crates/strobe-sound/src/`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

Download the free recorded instruments with a script, carry their licence, locate them on disk, and have one table of names for all 128 General MIDI instruments.

## Files

- new `bin/instruments` (say at the top what it does)
- new `crates/strobe-sound/instruments-LICENSE.txt`
- new `crates/strobe-sound/src/bank.rs` — names table, licence constant, finding/locating the instrument file (reading/cutting is 966)
- `crates/strobe-sound/src/lib.rs`
- `crates/strobe-sound/tests/bank_names.rs`
- `README.md` or the file that lists what Strobe uses

## The instruments

**FluidR3 Mono GM** by Frank Wen, made mono by Michael Cowgill, version 2.315. MIT licence. 14,540,067 bytes as SF3 (its samples are packed as Ogg Vorbis).

- From: `https://raw.githubusercontent.com/beicause/soundfont/a117f6b4ec0ac9482ed3eff8e674e89557386625/FluidR3Mono_GM.sf3`
- sha256 `bac3363e097d182d2659db2e84a00f1c68d6c712181addc77c9f51da23a24897`

`bin/instruments` fetches it to `${XDG_DATA_HOME:-~/.local/share}/strobe/instruments/FluidR3Mono_GM.sf3` (on a Mac `~/Library/Application Support/Strobe/instruments/`), checks the hash, and leaves it when it is there and right. It is not in the repository. Packages for people will include it; that belongs to the release step.

Locating: it is found at `STROBE_INSTRUMENTS` (a file), else at that place, else beside the program in `instruments/`. Write `pub fn instruments_file() -> Option<PathBuf>` in `bank.rs`. When there is none, nothing fails: 340's waves play, and `Bank`/`instruments()` in 966 answers "The recorded instruments are not installed. Run bin/instruments."

**The MIT notice has to travel** with the instruments and with anything cut from them. Put its text in `crates/strobe-sound/instruments-LICENSE.txt` (take the wording and the names from the licence file that belongs to the font; it is `https://raw.githubusercontent.com/musescore/MuseScore/v2.1.0/share/sound/FluidR3Mono_License.md` — it also names Ethan Winer and Michael Schorsch and holds the README and COPYING; do not write it from memory). `bank.rs` exports it as a constant `pub const LICENSE: &str`, and says in a comment that every export with recorded instruments must add it to the game's notices. Mention the instruments and licence in `README.md` or the file that lists what Strobe uses.

## Names

`plays` takes a name for each of the 128 General MIDI instruments, short and in lower case with dashes: `piano bright-piano … bass-acoustic bass-finger bass-pick … violin … flute … drums`. Write the table in `bank.rs` once, with the program number, the label for people ("Finger bass") and the group ("Basses") for the menu.

`drums` is bank 128, program 0; other kits are `drums-room`, `drums-power`, `drums-electronic`, `drums-jazz`, `drums-brush`. The table includes them only if the font has them; 966 checks the font's preset list and drops what is not there.

Song files (341) use the same names in `plays`. Keep the table where both can read it.

## Tests

- The names table has all 128 instruments, every name is unique and lowercase-with-dashes, and every entry has a program number, label and group.
- `drums` is bank 128, program 0.
- `instruments_file()` finds `STROBE_INSTRUMENTS` first, then the standard place, then the place beside the program; test the precedence using temporary paths without needing the real file.
- `bin/instruments` is executable and fails with a clear message when the download is unavailable; do not run it in the normal test suite (network). Say in the report if you did not test a real download.

## Left out

Reading/cutting the bank (966), synthesis, exports and the music command (967), page download UI (975).

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound --test bank_names`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
