# Songs as text

A song made in Strobe is a short YAML file. People change it on a page, agents change it as text, and games play it directly. Nothing made by an agent is only a recording. Plans 340 to 364 build this; MIDI, the waves and the recorded instruments are in `sound-and-tables.md`.

## The file

`music/theme.song.yaml`:

```yaml
strobe: 1
tempo: 96
beats: 4/4
key: A minor
instruments:
  lead: {plays: square, volume: 0.5}
  keys: {plays: piano}
  kit: {plays: drums}
patterns:
  tune:
    for: lead
    bars: 4
    notes:
      1,3: A4 1/4, C5, E5 1/2
      2: D5 1/2, r 1/4, C5
      4: A4 1/1
  chords:
    for: keys
    bars: 4
    notes:
      1-2: (r 1/8, :Am) x4
      3: (r 1/8, :F) x4
      4: :E7 1/1?
  beat:
    for: kit
    bars: 1
    hits:
      kick: {1: x--- x--- x--- x---}
      snare: {1: ---- x--- ---- x---}
parts:
  - {name: calm, bars: 4, rows: [tune]}
  - {name: fight, bars: 8, rows: [tune +12, chords 50%, beat]}
locked: [beat, tune 1-2]
marks:
  - {at: tune 4, say: "leads nowhere, let it climb"}
```

**Top.** `tempo` in quarter notes a minute, 20 to 400. `beats` is the length of a bar. `key` is the scale the page shows. `swing`, 50 to 75, left out 50: how much of a quarter note the first of two eighths takes. `again`: the part the song goes back to at its end; left out the first, `none` for a piece that ends.

**Instruments** have a name and `plays`: a wave, a recorded instrument or a SoundFont of the project (`sound-and-tables.md`, "Music"), `volume` 0 to 4 (left out 0.7), `pan` -1 to 1, `mute`.

**Patterns** belong to one instrument and are `bars` long. `notes` gives the bars by number: `1:` one bar, `3-4:` both the same, `1,3:` bars 1 and 3. A bar that is left out is silent.

| In a bar | Means |
|---|---|
| `A4 1/4` | Name, octave, length as part of a whole note. C4 is the middle C, A4 is 440 Hz. `F#3`, `Bb2`. |
| `A4 1/8, C5, E5` | A length holds until another one is given, within the bar. The first note of a bar has one. |
| `r 1/4` | A rest |
| `A3+C4+E4 1/2` | Together |
| `:Am 1/2`, `:F#m7`, `:G4` | A chord by name, its root in octave 3 or the one given |
| `A2 1/8 x8`, `(r 1/8, :Am) x4` | Repeats a note or a group |
| `1/12`, `1/6`, `3/8` | Thirds, dotted notes: any fraction |
| `C5 1/4!`, `C5 1/4?` | Loud, soft |
| `A4 1/1~` | Goes on into the next note of the same name, also over the bar's end |

**The lengths in a bar add up to exactly one bar.** So a mistake is found and named: "music/theme.song.yaml:14 tune, bar 2 is 1/8 too long". Notes of different length at the same time go into a second pattern for the same instrument.

**Drums** have `hits`: for each drum a bar as signs, `x` a hit, `X` a loud one, `-` nothing; spaces do not count. The signs share the bar evenly, so 8, 16, 12 or 32 are all right. Drums: `kick snare rim clap hat pedal open low-tom mid-tom high-tom crash ride bell shaker cowbell`.

**Parts** are played in order. A row is a pattern, and may add which bars of it (`tune 5-8`), half steps up or down (`tune +12`) and how loud (`tune 50%`), in this order. A pattern that is shorter than the part begins again; one that is longer is cut off. A part may have its own `tempo`.

**`locked`** holds what must stay, **`marks`** what should change and why. Each names a pattern, bars of it, `part fight` or `instrument lead`. Any agent sees both.

## Rules that keep it alive

- `strobe: 1` is the version. A newer Strobe opens every older song. Names it does not know are kept and told by `strobe check`, never thrown away.
- Comments, order and untouched lines stay as they are when the page or a command changes something (`yaml.rs`, 062).
- **Words are words.** A pattern may be called `off`, `no` or `1st`. Many YAML readers make `off` into false; ours does not (062). In the trial below this was the one mistake that YAML itself brought.
- Kept free for later: `echo` on an instrument, `plays: audio/pluck.sound.yaml` for sounds made in Strobe, `@` after a length for notes a little before or after the beat.
- Everything becomes the one `Song` of 340 before it is played: one player for the editor, videos, programs and web games.
- A finished game holds no YAML: 410 packs the worked out `Song`, without marks and locks.
- MIDI is for bringing songs in and out. A `.mid` plays as it is; **Make a song of it** turns it into patterns, and the `.mid` stays.

## Why this notation

Tried on 2026-12-27: agents wrote the same ten songs by hand, with no program to check them.

| Notation | Medium model: tokens a note | Mistakes | Small model: tokens a note | Bars written | Mistakes |
|---|---|---|---|---|---|
| Notes in a row, JSON | 12.3 | 1 | 12.8 | 171 | 0 |
| Notes in a row, YAML | 12.0 | 0 | 12.2 | 168 | 0 |
| Each note with its place in the bar, YAML | 13.5 | 3 | not tried | | |
| **Bars by number, lengths that hold, repeats, chord names, YAML** | **7.1** | 1 | **4.3** | **380** | 0 |

- **What helps is the notation, not YAML by itself:** YAML alone saved 2 to 5 %. It is easier to read and to change by hand, needs no closing brackets, and allows comments. The new notation saved 40 % and more, and the small model wrote more than twice as much music with it.
- Not one bar in any song added up wrongly.
- Four of the five mistakes were a pattern of 8 bars in a part of 4, which the trial forbade. So now it is allowed and cut off. The fifth was the pattern called `off`.
- Ten changes to the ten songs took 24 steps with the new notation and 39 to 42 with the others: moving a bass down an octave is `-12` in one row.
- Ties, bars of a pattern and loudness of a row were what the agents missed. They are in the format above and were **not** part of the trial.
- Tokens were counted with one public tokenizer, so they compare the notations and are not exact for any model. How good the music is, a person must judge.
