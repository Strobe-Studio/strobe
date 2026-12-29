# Layered sounds: format, layers and filters
<!-- dangle: depends=958,300 -->

Carries out "Sounds made of layers" of `docs/design/sound-and-tables.md`, first part.

This is part 1 of the old plan 302. Whole-sound effects and versions are 961; project integration is 962. Do not write them here.

Read first: `AGENTS.md`, `docs/design/sound-and-tables.md` ("Sounds made of layers"), `crates/strobe-sound/src/` (300, 536), `crates/strobe-core/src/yaml.rs`, `.agents/skills/verify/SKILL.md`. Look at the code as it is now. If a name has moved, find it with `rg` and keep the behaviour below; do not rename unrelated code.

## Goal

`audio/rifle.sound.yaml` puts a sound together from recordings and simple waves, and `make` turns it into an ordinary `Take`. The recordings stay as they are.

## Files

- new `crates/strobe-sound/src/layers.rs`
- new `crates/strobe-sound/src/effects.rs` (filters only here; 961 adds more)
- `crates/strobe-sound/src/lib.rs`
- new `crates/strobe-core/src/layered.rs` — YAML through `yaml.rs`, with the line of every mistake
- new `crates/strobe-sound/tests/layers.rs`
- new `crates/strobe-core/tests/layered.rs`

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

`Layered` has `from_value` and `to_value`; `strobe-sound` knows no YAML. `strobe-core`'s `layered.rs` reads and writes the YAML with `yaml.rs` and gives each mistake its line.

## Making a sound

```rust
pub struct Layered { … }
pub fn make(l: &Layered, load: &mut dyn FnMut(&str) -> Result<(Arc<Take>, Tuning), String>, seed: u64) -> Result<Take, String>;   // 48,000 Hz
```

`make` works in `f32`: each layer goes through `Voice` (300) and its filters, and all are added up. In this part implement layer rendering and the `above`/`below` filters; 961 adds punch, distance, place, the soft bend of 300 and versions. The result is a `Take`, so mixer, video, game and browser need nothing new.

**Filters, measured in Rust before this was written:**

- **`above`, `below`:** a biquad of second order, Q 0.7071. `above: 200` takes 12 dB from 100 Hz and nothing from 1,000.

## Tests

- Round trip of the whole YAML shape; ranges; each mistake with its line (core).
- One plain layer: the same samples as the recording. Two layers with `at`: the second begins at its sample. `silent`.
- A slide from 120 to 45 Hz has those pitches at its ends (count the crossings).
- Filters at three pitches: `above: 200` takes about 12 dB at 100 Hz and about 0 dB at 1,000 Hz; mirror for `below`; both together.
- A wave without a fade has no click at either end.
- A layer that plays another `.sound.yaml` is refused with its line.

## Left out

Punch, distance, place, soft bend, versions and caching (961), project integration/check (962), commands (303), page (305), asking AI (306), a place chosen by game/map, compressors, sounds in browsers (450).

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound --test layers && cargo test -q -p strobe-core --test layered`.
- Every test above exists and passes.
- Say plainly what you did not test. Do nothing from "Left out".
