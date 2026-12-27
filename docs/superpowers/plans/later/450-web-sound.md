# Sound in the browser
<!-- dangle: depends=440 -->

Read first: `AGENTS.md`, `docs/design/publish.md`, `.agents/skills/verify/SKILL.md`. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

## Goal

The web player plays a scene's sounds in step with its picture, starts them after the first tap as browsers demand, and does not wait for sound that is still on its way.

Files: new `crates/strobe-web/js/sound.js`; `js/player.js`, `js/looks.css.js`; `crates/strobe-web/size.json`; new `tests/sound.mjs`. `crates/strobe-sound/Cargo.toml`, `src/lib.rs` (a feature); `crates/strobe-web/Cargo.toml`, `src/lib.rs`; `crates/strobe-publish/src/lib.rs` (one message).

## Playing

`sound.js`:

```js
export class Sounds {
  constructor(find)              // find(name) -> Uint8Array | null (not here yet) | undefined (not in the game)
  unlock()                       // call inside a tap; makes or resumes the AudioContext
  start(sounds, fps, frame)      // the scene's list, from this frame
  look()                         // called for each picture: starts what has arrived since
  stop(); pause(); resume()
  get muted(); set muted(m); get time()
}
```

- One `AudioContext` for the page, shared by all players, each with its own `GainNode`. Made on the first tap, not before: made earlier, browsers complain and hold it back.
- The browser decodes: `decodeAudioData` on a **copy** of the bytes (it takes the buffer away). WAV, MP3, FLAC, and OGG everywhere but older Safari; when decoding fails, say once in the console which file, and play the rest. No reader for MP3 and the like goes into the WebAssembly.
- Decoded sound is 10 MB a minute. Keep the ones of the open scene and at most 100 MB of others, letting go of the oldest.
- When, from where, how fast, how loud, fades, repeats and end come from **`cues(scene, frame)`** in `strobe-sound` (plan 300), the one set of rules for the editor, videos, programs and this. `scene()` of 420 gives them as JSON. Each cue becomes an `AudioBufferSourceNode` (`playbackRate`, `loopStart`, `loopEnd`, `start(when, offset, duration)`) and a `GainNode`. Fades are `t * t`: `setValueCurveAtTime` with 32 points. An `event` sound (310) starts only when the picture reaches its frame, and goes on over a repeat, 8 at once at most. `x / (1 + |x|^8)^(1/8)` over all of it: a `WaveShaperNode`.
- **Songs** (`.mid`, and `.song.yaml` of 341; the same holds for both here) do not play yet: no browser plays them, and 355 brings our own way, a little at a time. Until then they are left out of the list before anything else looks at it, so nothing waits for them, and a scene with nothing but a song counts as one without sound. One clear message, once for a game: "This game has MIDI music. The web player cannot play it yet; everything else plays." `strobe publish` prints it for `web` and `html`, and the page writes it to the console. Keep it in one place in each, so that 355 can take it out.
- **Sounds made of layers** (`.sound.yaml`, 302): the browser decodes their recordings, `strobe-web` makes the versions from them with `layers.rs`, which must need no kira, and hands them back as samples. From there each is a sound like any other. One at a time, between two pictures.
- `strobe-sound` gets a Cargo feature `speaker`, on by default, which holds everything that needs `kira` or `cpal`. `strobe-web` uses it without. `cargo tree -p strobe-web`, with and without `text`, then shows neither; add that to `bin/web --check`.
- **Late sounds.** `look` starts a sound that has been decoded since: at the place in its middle where it should be by now, with a fade in of 20 ms so it does not click.

## In step

Sound cannot jump, the picture can. While at least one sound plays, the picture's time is `context.currentTime` minus the start, less `context.outputLatency || context.baseLatency || 0`; otherwise `performance.now()`. Switch between the two without a jump: keep "time so far" and add what passes on the clock in use. When it repeats from the start, sounds start again, as in the window.

Pause, a hidden tab, out of sight: `context.suspend()` only when no other player on the page is playing; else stop the player's own sounds and start them again at the right place.

## When it starts

A scene **has sound** when its `sounds` list is not empty.

| | Without sound | With sound |
|---|---|---|
| `autoplay="auto"` | plays when it is seen | first picture and the play button |
| `autoplay="off"` | play button | play button |
| `autoplay="on"` | plays | plays silent, with a "tap for sound" mark in the corner; the tap turns it on at the right place |

After the tap:

1. `unlock()` inside the event itself (not after an `await`).
2. A sound that should be heard within the first second and has not arrived is waited for, at most 3 seconds, with a turning ring on the button. Then it starts without, and the sound joins in.
3. Everything else never waits.

Pressing the play button must also give the player the focus.

In a page inside an `<iframe>` without `allow="autoplay"` a tap inside it is still enough. If `context.state` is not `running` 300 ms after `resume()`, play on without sound and show the mark.

## Tests (`tests/sound.mjs`)

The browser of 430 runs without speakers but with a working clock. Replace nothing; read what `Sounds` holds.

- `first-bounce`: before a tap no `AudioContext` exists. A real tap through `Input.dispatchMouseEvent` starts both. The bounce is set to start 0.5 seconds in (frame 13 at 24 a second), within 5 ms.
- From frame 20: it starts in the middle, at 0.29 seconds, if it is that long.
- A server that holds back the sound's part for 2 seconds with a sound on frame 1: the frame stays at 1 for those 2 seconds, then both begin. Held back for 5 seconds: the picture starts after 3, and the sound joins at the right place, within 50 ms.
- A tone of 1 second made in the test, drawn through an `OfflineAudioContext` with the same node set-up: silence before its start and sound after.
- A scene with a sound and a song in `music/`: the sound plays, the message appears once in the console and once from `strobe publish`, and nothing waits. A scene with only a song starts like one without sound. A sound with trim, pitch and fades: its node has the numbers of `cues`.
- A broken MP3: the rest plays, one line in the console.
- Muted: the picture runs in the same time.
- 30 seconds of play: picture time and sound time are never more than 1.5 frames apart.
- By hand if you can: the Showdown in a real browser window is something only a person can hear. Say in your report that nobody has listened to it.

## Left out

MIDI songs (355), sounds from code (537), sounds within clips unless the format has them by now, effects such as echo.

## When you are done

- Quick check while working: `bin/web --check && node --test crates/strobe-web/tests/sound.mjs`.
- Every test above exists and passes. Look at the pictures you made.
- Say plainly what you did not test. Do nothing from "Left out".

Done when: `bin/web --check && node --test crates/strobe-web/tests/`
