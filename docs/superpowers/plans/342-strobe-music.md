# strobe music: look at, change, mark and lock songs
<!-- dangle: depends=341,350,068 -->

Read first: `AGENTS.md`, `docs/design/music.md`, `docs/design/settings.md` ("Adding a setting or a command"), `crates/strobe-core/src/songs.rs` (341), `crates/strobe-cli/src/tools.rs` (067), `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

An agent that cannot hear finds out what a song is like, changes one place without touching another, and brings songs in and out as MIDI. Everything is there in the shell and over MCP. The page (362) uses the same commands.

Files: `crates/strobe-core/src/songs.rs`, new `src/songs/look.rs`, `src/songs/change.rs`, `src/songs/midi.rs` (split `songs.rs` into a folder), new `tests/song_changes.rs`; `crates/strobe-cli/src/tools.rs`, new `tests/music.rs`; the template's skill `songs`.

350 made `strobe music [folder]`, the list with instruments. It stays as `strobe music list`, also without a word after it.

## Look

`strobe music look theme`, as text and with `--json`:

```
theme: 12 bars of 4/4 at 96, 30 seconds, A minor, goes back to calm
calm   bars 1-4    tune
fight  bars 5-12   tune +12, chords 50%, beat
tune   lead, square   A4 to E5   6 notes a bar at most, 40 % silent
  1  A4 1/4, C5, E5 1/2
chords keys, piano    Am | Am | F | E7
Look at: bar 5, lead and keys lie in the same octave. Bar 4 of tune: G# is outside A minor (it belongs to E7).
```

The hints are worked out, never guessed: notes outside the key that no chord of that moment holds; two instruments within a third for more than two bars; an instrument louder than all others together; a loop whose last note is more than an octave from its first; a bar with more than 16 notes of one instrument; the same bar more than 8 times. Each has a test with a song that has it and one that has not. `--picture out.png` draws the notes as the page does, for agents that can see (a plain picture of our own here: time across, keys up, a color for each instrument).

## Change

`strobe music change theme '[…]'`, one or a list; all of them or none. `--try` says what would change and writes nothing.

| Command | Does |
|---|---|
| `{"do":"set_bars","pattern":"tune","bars":{"4":"A4 1/8, B4, C5, E5, A5 1/2"}}` | writes bars; `null` takes one out. For drums with `"drum":"kick"` |
| `{"do":"add_pattern","name":"tune-b","for":"lead","bars":4,"like":"tune"}` | `remove_pattern`, `rename` (also in parts, marks and locks) |
| `{"do":"shift","pattern":"tune","bars":"1-2","by":-12}`, `"by":"2 of the key"` | by half steps, or by steps of the scale: a voice a third above is `like` and `"2 of the key"` |
| `{"do":"strength","pattern":"tune","bars":"all","beats":[1],"to":"loud"}` | loud, plain, soft |
| `{"do":"stretch_bars","pattern":"tune","to":8}` | longer or shorter pattern |
| `{"do":"instrument","name":"lead","plays":"flute","volume":0.6}` | also adds one; `null` takes a field out |
| `{"do":"part","name":"fight","bars":8,"rows":["tune +12","beat"],"after":"calm"}` | also adds one; `remove_part`, `move_part` |
| `{"do":"top","tempo":120,"key":"C major"}` | |
| `{"do":"mark","at":"tune 3-4","say":"sadder"}`, `unmark`, `lock`, `unlock` | |

- A change goes through `yaml.rs`: only the lines of that bar, comments stay. A range such as `1,3` of which one bar changes is split.
- **Locked is locked:** a command that would change the sound of a locked place is refused with its name, unless `"even_locked": true`. Changing an instrument's sound counts for all its patterns. What is compared are the notes that are heard, so writing a bar in another way is allowed.
- `SongFile::same(&self, other, at) -> bool` compares a place note for note. 364 uses it to look over what an agent did by hand.
- Undo for the page: `SongEditor` in the style of `tuning.rs` if 320 is there, else of the scene's `Editor`: `open, run, undo, redo`, the stamp, and "changed outside" as for scenes.

## MIDI in and out

- `strobe music from theme.mid` writes `theme.song.yaml` and leaves the `.mid` alone. Finds the grid (whole note through 48, or 32) that moves the notes least; says how many moved and by how much at most. Equal bars become one entry, stretches of bars that come again become one pattern, chords that have a name get it only when they have the same notes. Names of tracks become instruments. What a song file cannot say (bends, pedal, a tempo that slides) is told in one line each. **An answer that must hold:** played, the new file has the same notes as the old at the same places, except for what it said.
- `strobe music out theme --to theme.mid` or `.wav`, `--part fight`, `--rounds 2`. The `.mid` has names, instruments as General MIDI programs, tempo and parts as markers.

## Tests

- Every command, and back with undo to the same bytes. The ten changes of the trial as commands: bar anew, a third above, one bar longer, an octave down, loud on the first beat, twice the kicks, a rest more, a new part, half a beat later, a tone up in one part only.
- Refused at a lock; the same notes written differently pass.
- A comment beside, above and inside a changed pattern stays.
- MIDI there and back for the example, for one with thirds, and for one played freely (random shifts up to 20 ms).
- `look` against kept text. Over MCP: `look` and `change`, and the list of tools against its kept text.
- The skill's part "Change a song": look first, change by command, look again, `strobe check`.

## Left out

The page (360, 362), asking an agent for a song (364), sound files into notes.

## When you are done

- Quick check while working: `cargo test -q -p strobe-core --test song_changes` and `cargo test -q -p strobe-cli --test music`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
