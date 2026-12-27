# Sounds made of layers
<!-- dangle: depends=591,300 -->

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md` ("Sounds made of layers"), `crates/strobe-sound/src` (300, 536), `crates/strobe-core/src/yaml.rs`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

`audio/rifle.sound.yaml` puts a sound together from recordings and simple waves, and plays wherever a sound plays. The recordings stay as they are.

Files: new `crates/strobe-sound/src/layers.rs`, `effects.rs`, `take.rs`, `lib.rs`; new `crates/strobe-core/src/layered.rs`, `project.rs`, `check.rs`; `crates/strobe-player/src/settings.rs` (the ending of sounds); `crates/strobe-game/src/host.rs` (names); new `crates/strobe-sound/tests/layers.rs`, `crates/strobe-core/tests/layered.rs`; the template's `project-layout` skill.

## The file

```yaml
strobe: 1
volume: 1
punch: 0.4            # how much the first moment stands out
place: street         # its echo
distance: 12          # meters
vary: 0.05
layers:
  crack:
    plays: audio/rifle/crack.wav
    above: 2000       # only what is higher than this, in hertz
    locked: true
  body:
    plays: [audio/rifle/body-1.wav, audio/rifle/body-2.wav, audio/rifle/body-3.wav]
    at: 0.01
    volume: 0.85
    pitch: -2
    below: 9000
  thump:
    wave: sine
    hertz: [120, 45]  # slides from one to the other
    for: 0.25
  bolt:
    plays: audio/rifle/bolt.wav
    at: 0.3
    volume: 0.7
    source: recorded on 2026-12-20
```

| Field of a layer | Left out | Range |
|---|---|---|
| `plays`: a sound file of the project, or several takes | | exactly one of `plays` and `wave` |
| `wave`: sine, square, triangle, saw, noise; with `hertz` (one or two numbers) and `for` (seconds) | | 20 to 20000; 0.005 to 10. Noise needs no `hertz` |
| `at`: seconds | 0 | 0 to 30 |
| `start end fadeIn fadeOut volume pitch vary` | as in 300 | as in 300 |
| `above`, `below`: hertz | all of it | 20 to 20000, `above` under `below` |
| `silent`, `locked` | false | |
| `source`: words | | |

| Of the whole | Left out | Range |
|---|---|---|
| `volume`, `vary` | 1, 0 | as in 300 |
| `punch` | 0 | 0 to 1 |
| `place`: none, room, hall, street, forest, field; `echo`: its strength | none, 1 | `echo` 0 to 2 |
| `distance` | 0 | 0 to 500 |

A wave without a fade gets 2 ms at both ends, and one with `hertz` fades out over its length, so nothing clicks. 1 to 12 layers. A layer cannot play another `.sound.yaml`. The settings beside a recording (300) count too.

## Made once, then an ordinary sound

```rust
pub struct Layered { … }                                             // from_value, to_value; strobe-sound knows no YAML
pub fn make(l: &Layered, load: &mut dyn FnMut(&str) -> Result<(Arc<Take>, Tuning), String>, seed: u64) -> Result<Take, String>;   // 48,000 Hz
```

`make` works in `f32`: each layer through `Voice` (300) and its filters, all added up, then punch, distance, place, the soft bend of 300. The result is a `Take`, so mixer, video, game and browser need nothing new.

When something varies (`vary`, or several takes) **six versions** are made, else one. Each time it plays another one is taken, never the same twice running; a video chooses by the seed of 300, so two renders are equal. `Takes` keeps them under the stamps of the file and of all its recordings, and makes them in the background.

## Effects, tried in Rust before this was written

- **`above`, `below`:** a biquad of second order, Q 0.7071. `above: 200` takes 12 dB from 100 Hz and nothing from 1,000.
- **`punch`:** two followers of the loudness, one quick (0.5 ms up), one slow (20 ms up), both 20 ms down. Gain `1 + 2 * punch * max(0, (quick - slow) / quick)`. At 1 the peak was 2.9 times as high, and the tail 2 dB louder.
- **`distance`** d: direct sound `1 / (1 + d/10)`, echo the square root of that, `below` at `18000 / (1 + d/60)`. Not tried; listen, and correct the numbers here if they are wrong.
- **`place`:** eight delay lines in a ring (Householder), each with one low pass, lengths `size` times 1, 1.127, 1.271, 1.409, 1.553, 1.733, 1.873, 2.017, made odd. Each line loses `10^(-3 * length / (rate * decay))` a round. The input is made dark once at `bright`; in the ring the low pass lies at four times that. Even lines go left, odd ones right.

| Place | Size ms | Decay s | Bright Hz | Begins after ms | Amount |
|---|---|---|---|---|---|
| room | 13 | 0.35 | 7000 | 3 | 0.25 |
| hall | 47 | 1.8 | 5000 | 18 | 0.35 |
| street | 61 | 1.2 | 3500 | 35 | 0.35 |
| forest | 73 | 0.9 | 1800 | 45 | 0.20 |
| field | 97 | 1.4 | 1200 | 120 | 0.10 |

The measured decay was within 0.1 s of what was asked. A shot of 0.4 s took 2 to 7 ms to make.

## In the project

- `kind` gives `sound` for `.sound.yaml`. `strobe check`: broken files with their line, missing recordings, `rifle.wav` beside `rifle.sound.yaml` ("Code cannot tell them apart. Rename one."). The recordings of a layered sound count as used.
- Scenes: `{src: audio/rifle.sound.yaml, at: 13}`. Code: `this.sound("rifle")`.
- `project-layout`: recordings of layers go into a folder with the sound's name.

## Tests

- Round trip, ranges, each mistake with its line.
- One plain layer: the same samples as the recording. Two layers with `at`: the second begins at its sample. `silent`. A slide from 120 to 45 Hz has those pitches at its ends (count the crossings).
- Filters at three pitches; the decay of each place within 10 %; no value is ever not a number, also for silence and for a single loud sample.
- Six versions differ, never the same twice running; two renders are equal; the game's own random numbers are untouched (536).
- A changed recording and a changed number are both heard at the next play.
- 20 layered sounds of 1 second, all versions: print the time and the memory.
- Nobody listened: say so, and leave `/tmp/strobe-layers.wav` with one example at each place for the person.

## Left out

The command (303), the page (305), asking AI (306), a place chosen by the game or the map, compressors, sounds in browsers (450).

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound --test layers && cargo test -q -p strobe-core --test layered`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/test`
