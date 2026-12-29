# Song files: read, mistakes and write_bar
<!-- dangle: depends=965,062 -->

Carries out "Songs written as text" of `docs/design/music.md` (the whole format is the specification).

This is part 1 of the old plan 341. Project integration and the songs skill are 968. Do not write them here.

Read first: `AGENTS.md`, `docs/design/music.md` (the whole format), `docs/design/sound-and-tables.md` ("Music"), `crates/strobe-core/src/yaml.rs` (062), `crates/strobe-sound/src/song.rs`, `waves.rs`, `voice.rs` (340, 965), `.agents/skills/verify/SKILL.md`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

A `.song.yaml` is read and written with exact fractions, played as a `Song`, and every mistake is told with its line in words a small model can act on.

## Files

- new `crates/strobe-core/src/songs.rs`
- `crates/strobe-core/src/yaml.rs` — only what songs need; add tests there
- `crates/strobe-sound/src/song.rs`, `waves.rs`, `voice.rs` — `Section`, `again`, and looping to a place
- new `crates/strobe-core/tests/songs.rs`
- new `crates/strobe-core/tests/data/songs/`

## Where it lives

Reading is in `strobe-core`; playing in `strobe-sound`, which must not know YAML and must not depend on `strobe-core`.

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

- Fractions are exact (two `i64`, kept shortest). `per_quarter` is 960; a length that is no whole tick is rounded where the note begins, never added up.
- One `Track` for each instrument, in the file's order. Strength: `?` 50, plain 90, `!` 120. A row's per cent multiplies the strength of its notes, at most 127.
- `swing` moves what lies on the second eighth of each quarter, and lengths that end there.
- `~` joins notes of the same key, also into the next bar of the part, also when the pattern begins again. Nothing to go on into: a mistake that does not stop the song.
- `again` and 340's `loops_at`: a song may now go back to a place that is not its start. `Voice` gets the place beside the sample of the end. A `.mid` goes back to 0 as before.
- Limits as in 340: 200,000 notes, 1 hour. `x` at most 999.

## Reading YAML here

`yaml.rs` (062) does it: `read_words`, so that `off`, `no` and `1` are names as they are written, and its writer, which leaves `2: D5 1/2, r 1/4, C5` and `1: :Am 1/1` without quotes in block form. Quotes that a small model puts around a bar are read as well. What is missing there for songs, add there, with its test.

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

## Tests

- The example of `music.md` to its exact list of notes, written out in the test.
- Each row of the table of what is in a bar; each sentence above; ties within a bar, over a bar, over the end of a pattern; `swing`; thirds: twelve of 1/12 are one bar; `tune 5-8 +12 50%`; a longer pattern cut off; 3/4 and 6/8; `again` at a part; `none`.
- Patterns called `off`, `no`, `1st`, `null`.
- `write_bar` and back for 10,000 random bars: the same notes.
- The same tune as a `.mid` (built in the test) and as a song file give the same samples.
- A song of 200 patterns is read in under 20 ms in a release build. Print it.

## Left out

Project integration, `.song.yaml` as a project source, `strobe check`, and the songs skill (968); `strobe music` and changing songs (342, 971–972); choosing parts while a game runs (343, 973); the page (360, 362); `echo`, Strobe-made instruments, `@`, web games (355).

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test songs` and `cargo test -q -p strobe-sound`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
