# Songs written as text: read, check, play
<!-- dangle: depends=340,062 -->

Read first: `AGENTS.md`, `docs/design/music.md` (the whole format; this plan carries it out), `docs/design/sound-and-tables.md` ("Music"), `crates/strobe-core/src/yaml.rs` (062), `crates/strobe-sound/src/song.rs` (340), `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

A `.song.yaml` in `music/` plays wherever a `.mid` does, and a mistake in it is told with its line, in words a small model can act on.

Files: new `crates/strobe-core/src/songs.rs`, new `tests/songs.rs`, new `tests/data/songs/`; `src/yaml.rs`, `project.rs`, `check.rs`, `lib.rs`; `crates/strobe-sound/src/song.rs`, `waves.rs`; the template's new skill `songs` and its row in `AGENTS.md` (with the copies in `examples/first-bounce`).

## Where it lives

Reading is in `strobe-core`, playing in `strobe-sound`, which must not know YAML and must not depend on `strobe-core`.

```rust
// songs.rs
pub struct SongFile { /* the text, and what is in it with line numbers */ }
pub struct Mistake { pub line: usize, pub says: String, pub stops: bool }   // stops: the song cannot play
pub fn read(text: &str) -> (SongFile, Vec<Mistake>);
impl SongFile {
    pub fn song(&self) -> (Song, SongTuning);
    pub fn bar(&self, pattern: &str, bar: u32) -> Result<Vec<Sung>, Mistake>;    // Sung { at, long, keys, strength, tied }: fractions of a whole note
}
pub fn write_bar(notes: &[Sung], bar: Ratio) -> String;                        // the shortest way to write it
// song.rs, new in Song
pub struct Section { pub name: String, pub from: u32, pub to: u32 }            // ticks
pub sections: Vec<Section>, pub again: Option<u32>                              // where it goes back to; None: it ends
```

- `Project::song(path)` gives `Song` and `SongTuning` for both kinds of file; `Takes` asks only that. `.song.yaml` has no file beside it: its own `volume`, `plays` and so on are the tuning.
- Fractions are exact (two `i64`, kept shortest). `per_quarter` is 960; a length that is no whole tick is rounded where the note begins, never added up.
- One `Track` for each instrument, in the file's order. Strength: `?` 50, plain 90, `!` 120. A row's per cent multiplies the strength of its notes, at most 127.
- `swing` moves what lies on the second eighth of each quarter, and lengths that end there.
- `~` joins notes of the same key, also into the next bar of the part, also when the pattern begins again. Nothing to go on into: a mistake that does not stop the song.
- `again` and 340's `loops_at`: a song may now go back to a place that is not its start. `Voice` gets the place beside the sample of the end. A `.mid` goes back to 0 as before.
- Limits as in 340: 200,000 notes, 1 hour. `x` at most 999.

## Reading YAML here

`yaml.rs` (062) does it, with two additions, each with tests there:

- `read` gives names and values that `songs.rs` asks for **as they are written**: `off`, `no`, `1`, `050` are words. Add `read_words` if `read` makes numbers of them.
- **Writing:** in a block, a value with commas, brackets or a `:` that no space follows needs no quotes, so `2: D5 1/2, r 1/4, C5` and `1: :Am 1/1` are written plain; the same for names such as `1-2` and `1,3`. Inside `{ }` they do need them. The check "read it again and compare" stays. Quotes that a small model puts around a bar are read as well.

## What a mistake says

With line, pattern and bar, what is wrong and by how much. A test holds each sentence:

| Written | Says |
|---|---|
| `1: C5 1/4, D5, E5` in 4/4 | tune, bar 1 is 1/4 too short |
| `1: C5, D5 1/4` | tune, bar 1: the first note needs a length, such as C5 1/4 |
| `H4 1/4` | tune, bar 1: there is no note H4. Notes are A to G with # or b and an octave |
| `:Ammaj9b3` | …: no chord named Ammaj9b3, with the nearest |
| `3: …` in a pattern of 2 bars | tune has 2 bars, but bar 3 is written |
| a bar written twice, as `1-2` and `2` | tune, bar 2 is written twice |
| `rows: [tunes]` | part fight: no pattern "tunes". Is it "tune"? |
| a drum bar with 15 signs | beat, kick, bar 1 has 15 signs. 16 fit a bar of 4/4 |
| `bars` missing | tune: say how many bars it has: bars: 4 |
| an unknown name in the file | does not stop: "echo" is not known to this version. It is kept |

A broken bar is silent and the rest plays, so one slip does not silence a game. A file that is no YAML does not play.

## In the project

- `.song.yaml` is allowed as `src` in `audio` of a scene and of a shot, in `sounds.music("theme")` and `sound("theme")` (536), and in `files()` under music. A name stands for `theme.song.yaml`, else `theme.mid`, else a recording; two of them: `strobe check` says which one plays.
- `strobe check` gives every mistake of every song with file and line.
- A saved change is heard at the next Play, by the stamp, as for other sounds.

## The skill `songs`

At most 90 lines: the format from `music.md` with one complete example, the table of what is in a bar, "run `strobe check` after writing", and six rules for music that works in a game: a loop ends so that its start follows; bass on the root when the chord changes; leave room, not every eighth filled; a melody has a shape that comes back changed; two instruments not in the same octave; quieter than the sounds of the game. **A test reads each example in the skill and in `music.md`.**

## Tests

- The example of `music.md` to its exact list of notes, written out in the test.
- Each row of the table of what is in a bar; each sentence above; ties within a bar, over a bar, over the end of a pattern; `swing`; thirds: twelve of 1/12 are one bar; `tune 5-8 +12 50%`; a longer pattern cut off; 3/4 and 6/8; `again` at a part; `none`.
- Patterns called `off`, `no`, `1st`, `null`.
- `write_bar` and back for 10,000 random bars: the same notes.
- The same tune as a `.mid` (built in the test) and as a song file give the same samples.
- A song of 200 patterns is read in under 20 ms in a release build. Print it.
- `strobe render` of a scene with a song has sound.

## Left out

The command and changing songs by command (342), choosing parts while a game runs (343), the page (360, 362), `echo`, sounds made in Strobe as instruments, `@`, web games (355).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test songs` and `cargo test -q -p strobe-sound`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
