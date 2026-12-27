# Scripts from a .fla of before Flash CS5
<!-- dangle: depends=584 -->

Read first: `AGENTS.md`, `docs/design/game-code.md`, `docs/design/library.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved. Also `crates/strobe-cli/src/flash/`, above all what 584 made.

## Goal

`strobe import-fla old.fla <folder> --swf game.swf` takes the drawings, sounds and pictures from the `.swf` as 584 does, and the scripts the maker wrote on frames and buttons from the `.fla`: whole, with comments, one file for each symbol. **They are never run and never translated by a program.**

Files: `crates/strobe-cli/Cargo.toml`; new `crates/strobe-cli/src/flash/scripts.rs` (writing script files, 586 goes on with it) and `flash/older.rs` (reading); `main.rs`, `flash/library.rs`; new `crates/strobe-cli/tests/older_fla.rs`; `README.md`.

**Test files are made by the tests.** Never use, copy or name a file of the user's in this repository, its tests or your report's examples. Files on this computer may be read for trying things out, never written, and results go to the system's temporary folder.

## The file

It begins `D0 CF 11 E0` and is a compound file, a form Microsoft has published. One that begins `PK` is newer: until 580 has landed say "This .fla is from Flash CS5 or later and cannot be read yet. Use its .swf: strobe import-swf game.swf <folder> --game". Read the older one with `cfb = "0.17"` (MIT, plain Rust): `CompoundFile::open` on a `Cursor`, never opened for writing. Streams:

| Name | Holds |
|---|---|
| `Contents` | the library's list, and Flash's own components |
| `P 1 1230000000` | a scene's timeline |
| `S 12 1230000000` | a symbol's timeline |
| `M 3 1230000000` | a picture or sound: not read, these come from the `.swf` |

The rest of the form was never described. This plan reads only strings; keys and layers follow in 577, so keep the streams and the numbers of their symbols within reach. What follows was checked on 16 real files of ActionScript 2 and 3, from about Flash 8 to CS4 (the versions were not read out). Every text in them that looks like the maker's script was found this way, 647 in all, and none was cut off.

**A string** in a stream is `FF FE FF`, its length in letters, then UTF-16 little-endian. The length is one byte; if that is `FF`, a `u16` follows; if that is `FFFF`, a `u32` follows. All three occur; one script had over 100,000 letters. Look for `FF FE FF`, take the string when it fits into the stream and is valid UTF-16, and go on **after** it; else go on one byte further. Never look for runs of readable letters instead: that also finds the words of text fields, and breaks at the first letter that is not Latin.

**Which strings are scripts,** in `S` and `P` streams only:

1. A frame's script is followed by 20 zero bytes and then `FF FE FF`. Empty strings do not count.
2. A script on a button or an instance (ActionScript 1 and 2) begins with `on (` or `onClipEvent (`, after spaces and comments.

Nothing else. A string that fits neither but has `gotoAnd`, `_root`, `function` or `var ` in it goes to `unsure.txt`, so that a file of another version loses nothing without a word.

**`Contents` is not searched for scripts.** It has long texts that look like classes (`intrinsic class`, `<componentPackage`, `<classDefs>`): descriptions of Flash's own components. Not the maker's work; they are left out. Real classes of the maker lay in `.as` files beside the `.fla` (586 takes them with `--as`).

## Which symbol a stream is

In `Contents`, find one byte with the length of the stream's name, then that name in UTF-16, without `FF FE FF`. **The next string after it is the symbol's name** in the library, for `P` the scene's. In all 16 files this was so for every stream that is listed at all, and each was listed once.

- **Not listed:** left behind by an earlier save, in some files more than half of the `S` streams. Mostly old copies. A script there that equals one in a listed stream is dropped; the others go to `left-over/`, since they can be all that is left of something.
- **The clip:** if one of the next 12 strings of the same entry (at most up to the next stream's name) is the name of an export in the `.swf`, that is its linkage name, and the script belongs to that clip: `clip` of `library.csv`. Otherwise no clip is claimed here; 578 can prove more. Do not guess by similar names. Keep each stream's strings and scripts in memory for it.
- Folders of the library are not known. Two symbols can then have one name; the second file gets the stream's number: `walk-12.as`.

## What is written

```
references/flash/scripts/
  library/soldier.as
  library/walk-12.as
  scenes/Scene 1.as
  left-over/S-87.as
  unsure.txt                 only when there is something
```

```as
// Symbol "soldier", clip library/units/Soldier. 3 scripts, in the order of the file.
// The frames they stood on are not known.

// ---- 1 of 3, on a frame
stop();
```

- Line ends become `\n`; nothing else in a script is changed. Equal scripts in one symbol are written once: `// ---- 2 of 3, on a frame, 4 times`.
- `library.csv` gets the column `script`.
- The order in the stream is layer by layer, not frame by frame (577 finds the frames). Never write a frame number that was not read; say it as above.
- At the end one line: `Scripts: 41 from 30 symbols, 6,300 lines. 4 more from earlier saves are in left-over.`

**Without `--swf`:** only the scripts, and: "Drawings and sounds of a .fla from before Flash CS5 cannot be read. Add its .swf: --swf game.swf". The exit code is 0.

**Limits:** files up to 500 MB, streams up to 200 MB, 100,000 scripts. A stream that cannot be read is named in the notes and the others go on. A file that `cfb` refuses: "This .fla is damaged." and what `cfb` said.

## Tests

A helper makes compound files with `cfb`'s own writer, with `Contents`, `P` and `S` streams built from made-up bytes around the strings:

- Scripts of 5, 300 and 70,000 letters, so all three lengths; one with Japanese, an umlaut and a tab; compared letter by letter.
- `FF FE FF` in the middle of other bytes, with a length that does not fit: skipped, and the real string after it is found.
- A text field whose words are "function follows form": not a script, and listed in `unsure.txt`.
- `on (release)` with a comment before it; `onClipEvent`.
- A component's `intrinsic class` in `Contents`: nowhere in the output.
- A stream that is not listed: an equal script is dropped, a different one is in `left-over/`.
- Two symbols of one name. A linkage name that the `.swf` exports gives the clip; one it does not export gives none.
- Without `--swf`: the sentence, and the scripts are there. The `.fla` is unchanged afterwards.
- 5,000 damaged files: no panic, each under 50 ms.

## Left out

Drawings, sounds and pictures of older `.fla` files, keys, layers and frame numbers (577), folders of the library, names for clips (578), files of before Flash 8 (they may hold one byte a letter: when an `S` stream has no `FF FE FF` at all, say "This .fla is older than Flash 8; its scripts were not found."), the guide to the scripts and classes that exist only compiled (586).

## When you are done

- Quick check while working: `cargo test -q -p strobe-cli --test older_fla`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `scripts/test.sh`
