# MIDI music in web games
<!-- dangle: depends=350,490 -->

Read first: `AGENTS.md`, `.agents/skills/scene-format/SKILL.md`, `.agents/skills/verify/SKILL.md` and the design note named below. Names and line positions below are from when this was written. Look at the code as it is now, and keep the behaviour described here when a name has moved.

Also read `docs/design/publish.md` and plans 340, 350, 410, 450 and 480 (perhaps in `done/`).

> **Song files came first.** 341 (`.song.yaml`, `docs/design/music.md`) and 343 (`singer.rs`, going from part to part) have landed before this. So wherever `.mid` stands below, song files are meant as well. `singer.rs` is there: check it against the section below, and add only what is missing. New for the browser: the engine gets `singer_go(n, section, at, then)`, `singer_level(n, track, to, over)` and `singer_place(n)`, and going "now" or on the "beat" stops the nodes that wait and sings anew from there, with a fade of 10 ms. The pack holds the worked out `Song` (410), so no YAML reader comes into the web player; test it with `cargo tree`.

## Goal

A web game with `.mid` music starts it at once, repeats it without a gap and uses little memory. The instruments its songs need travel in the game, with their notice. The player code is our own `song.rs`, `waves.rs` and `sampled.rs`; no browser plays MIDI by itself.

**What is there already.**

- 410 packs the songs, their settings and one `music/instruments.sf2` made by `bank::needed` for all songs together.
- 480 puts the instruments' licence notice into the pack.
- 450 plays every other sound, but **no songs**: it leaves `.mid` files out and says so. `strobe-web` has `strobe-sound` without its feature `speaker`, and no `rustysynth` yet.

A song is not worked out whole and then played: 3 minutes are 63 MB as the browser holds them, and the music would begin late. So it is sung piece by piece.

Files: `crates/strobe-sound/src/lib.rs`, new `src/singer.rs`, `src/waves.rs`, `src/sampled.rs`, `src/bank.rs`, new `tests/singer.rs`; `crates/strobe-publish/src/lib.rs`, `src/web.rs`, `src/html.rs`; `crates/strobe-web/Cargo.toml`, `src/lib.rs`, `js/sound.js`, `js/player.js`, `size.json`, `tests/sound.mjs`, new `tests/song.mjs`.

## Take out what 450 put in for the time being

All of it goes, so nothing is left that says songs do not play. Look for "MIDI music" and `.mid` in `crates/strobe-web` and `crates/strobe-publish`:

1. the message "This game has MIDI music. The web player cannot play it yet; everything else plays." in `strobe publish`, for `web` and `html`;
2. the same message in the browser's console;
3. **the rule that leaves `.mid` files out of the scene's list** before anything looks at it. From now on a song is a sound like the others: a scene with nothing but a song **has sound**, so it shows the play button and starts with the tap, and a song in the first second is waited for;
4. in `tests/sound.mjs`, and wherever `strobe publish` is tested, the test that expects the message and the silent start. Turn it round: no message in either place, the song plays, and a scene with only a song waits for the tap.

## singer.rs: a song piece by piece

```rust
/// Sings a song from any place, as much as is asked for. No kira, no threads, no clock.
pub struct Singer { /* song, tuning, place, waves, synthesizers */ }
impl Singer {
    pub fn new(song: Arc<Song>, tuning: &SongTuning, bank: Option<Arc<Bank>>, rate: u32) -> Result<Singer, String>;
    pub fn seek(&mut self, seconds: f64);
    /// Left and right in turn. Fewer than asked: the song is over, its last notes too.
    pub fn sing(&mut self, out: &mut [f32]) -> usize;
    pub fn repeat(&mut self, on: bool);
}
```

- `waves::play` and the real instruments of 350 are built on it: a `Take` is a `Singer` at 44,100 Hz asked until it ends. One code, so a web game sounds like the editor. Their tests stay as they are and pass.
- **The size of the pieces must not be heard.** Cut the time at each note and control, not at the ends of pieces. `rustysynth` works in blocks of 64 samples and keeps the rest of a block, so the same notes at the same samples give the same sound however it is asked. Test that; do not trust it.
- **`seek`:** set program, volume, pan, bend and pedal as they are at that place, go back 4 seconds (or to the start), sing those silently, then go on. So notes that were struck before are heard as they fade. A note older than 4 seconds that is still held is struck at the start of those 4.
- **Repeating:** at the end of the last bar (`loops_at` of 340) held notes are let go and the song starts again, while what still sounds goes on. That is the tail 340 puts under the next round.
- `fadeIn`, `fadeOut`, `start` and `end` stay with `Voice` and `cues`; `volume` of tracks, `mute` and `pitch` belong to the singer.

## In the engine (strobe-web)

| Function | Does |
|---|---|
| `singer(at, len, rate) -> i32` | A singer for the song of that name. Its number, or -1 not in the game (`said` tells why), -2 the song or its instruments have not arrived. |
| `singer_seek(n, seconds: f64)`, `singer_repeat(n, on)` | |
| `singer_sing(n, frames) -> u32` | Works out at most that many. The samples are at `singer_at() -> *const f32`, left and right in turn, until the next call. |
| `singer_end(n)` | Lets it go. |

At most 8 at once; a ninth takes the place of the oldest that has ended, else -1. The bank is read once and shared. A song that plays waves only never waits for instruments.

## In the page (sound.js)

`class Song` beside `Sounds`, used for a cue whose file ends in `.mid`:

1. Make the singer with `context.sampleRate`, not 44,100. **Trap:** pieces of another rate are converted one by one by the browser, and each seam clicks.
2. Work out half a second and start it. Then keep 3 seconds ahead, in pieces of half a second, each an `AudioBuffer` in its own `AudioBufferSourceNode`, all into the cue's one `GainNode`.
3. The first starts at a whole sample: `t0 = Math.ceil(when * rate) / rate`. Piece `k` starts at `t0 + frames so far / rate`, counted in whole frames, never by adding up lengths.
4. Refill from the player's picture loop **and** from a timer each second. At most 4 ms for each picture: ask for 2,048 frames at a time and look at the clock in between. When less than 1 second is ahead, take 12 ms.
5. Browsers slow timers of hidden pages to one a second or less. The player pauses when hidden (450), so nothing is due; after coming back, go on from the paused place with `singer_seek`.
6. When a piece comes too late, do not start it late: seek to where the music should be, plus 50 ms, and come in with a fade of 20 ms. Count these; the tests read the count.
7. Pause, stop, another scene: stop the nodes that are waiting, `singer_end`. A stop fades over 10 ms so it does not click.

**In step with the picture:** as in 450; a song is one sound among others there. Starting in the middle of a scene is `singer_seek` with the place `cues` gives.

**Late instruments.** `music/instruments.sf2` can be the largest file of a small game. The picture waits for it as for every sound that begins in the first second, 3 seconds at most; then the song joins in at the right place. It is never played with waves in the meantime: two sounds for one tune is worse than a short silence.

No `AudioWorklet`: it needs a second file or a `blob:` address and a secure page, and one page from the disk (460) has neither for certain.

For the code of 537: a song's `speed` is a singer made for `rate / speed`, whose samples are put into buffers of `rate`, so it goes like a tape and no seam is converted. Offer it as `new Song(…, { speed })`; nobody calls it yet.

## Packing the instruments

- Check that 410 does what is said above, and that two songs with the piano carry it once.
- **The notice.** 480 has landed before this and puts `music/instruments-LICENSE.txt` into the pack for every target, when the instruments are the editor's own. Use that function; do not write a second one. What is new here is that a person can see it in web games too: `--to web` writes the same text beside `game.strobe` as `instruments-LICENSE.txt` (also in the `--zip`), and `--to html` puts it at the end of the page as an HTML comment, with `--` in it written `- -`. A project's own instrument file brings no notice, as in 480.
- What is packed is shown by `strobe publish` in its list of sizes as "Instruments: piano, flute, 4.4 MB". Over 5 MB add: "The drum kit is 6.3 MB of it. The wave noise costs nothing."
- Publishing on a computer without the instruments stops with 350's sentence. It never makes a game that sounds different from what was heard.

## Size

`rustysynth`, `midly`, `waves.rs` and `singer.rs` come into the web player with this plan. **Expect 56 to 60 KB more**, packed. Tried: `rustysynth` and `midly`, together with a little of `kira`, are 53 KB with the `web` profile of 420 and `wasm-opt -Os`; our own code comes on top. Over 70 KB: find out why (`wasm-opt --metrics`).

- That is more than the 3 % `bin/web --check` allows, for `strobe.wasm`, `strobe-text.wasm` and the `.js` file around each. Run `--record` once at the end, and say all numbers before and after.
- **No `kira`, `cpal` or Ogg reader may come along.** The browser gets a plain SF2 that `bank::needed` has unpacked already, so the part of `bank.rs` that unpacks SF3 belongs behind `speaker`. The check of 450 (`cargo tree -p strobe-web`) must still pass.
- **The limits.** There are two web players (420, 440), and songs come into both: without text 450,000 bytes, with room to spare (148 KB for the engine, 60 KB here); with text 1,000,000 bytes, of which about 760 KB are taken before this plan. Do not raise a limit: if a player with songs is over it, stop at that point and say by how much.

## Tests

In Rust (`tests/singer.rs`), with the tiny instrument file 350's tests write:

- Asked for in pieces of 1, 63, 64, 1,000 and 44,100 frames: the same samples each time, for waves and for instruments, and the same as the `Take`.
- `seek` to the middle of a song: from 0.1 seconds later on no more than 1 % off the energy of the same second in the `Take`, and the same notes.
- Repeating: no jump larger than elsewhere in the song at the seam, and the second round starts within one sample of the end of the last bar.
- Rates of 22,050, 44,100, 48,000 and 96,000: key 69 has 440 Hz within 1, and the song is equally long.
- With the real instruments, when installed: 3 minutes with 8 tracks. Print how long 1 second of music takes.

In the browser (`tests/song.mjs`, set up as in 450):

- A song of 60 seconds: the first piece is set to start less than 100 ms after the tap; never more than 4 seconds of samples are held.
- The pieces drawn through an `OfflineAudioContext` of 48,000 are the singer's samples, within 0.0001, also across the seams.
- 20 seconds of play with other work of 200 ms every second on the page: nothing comes late.
- Instruments held back by 5 seconds by the server: the picture starts after 3, the song joins at the right place within 50 ms.
- Pause for 2 seconds and go on; stop; another scene with another song. After each, no node of the old song is waiting.
- A game with waves only has no `music/instruments.sf2` and no notice. One with a piano has both in the pack, the notice once, and beside `game.strobe` or in the page; and the page works from `file://` as one file.
- The changed tests of "Take out what 450 put in": searching both crates for "cannot play it yet" finds nothing.

Print how much of the time singing takes in the browser (one song of 8 tracks). It has not been measured in WebAssembly: outside it, 4 seconds took 41 ms with `rustysynth` alone. If it is above 15 %, say so in the report with what takes the time.

## Left out

Making the instruments smaller (another packing of the samples), echo and hall, sounding notes from code, MIDI keyboards, changing instruments while playing, the native player (it uses the `Take` and has the memory).

## When you are done

- Quick check while working: `cargo test -q -p strobe-sound` and `bin/web --check && node --test crates/strobe-web/tests/song.mjs`.
- Every new test above exists and passes.
- Say plainly what you did not test. Nobody has listened to it: say so, and name a song in a test game that a person can open.

Done when: `bin/test`
